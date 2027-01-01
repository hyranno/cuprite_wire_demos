//! What the LEDs of the relays and the pins of the FPGA get. One pin drives two LEDs, with 330 Ω each.
//!
//! The FPGA is a voltage behind a resistance: between 0 Ω and [`PIN_OHMS`], as its datasheet has no typical value.

mod common;

use common::{PIN_OHMS, V3V3, assert_close, change, ground, resistor, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{IndependentSource, analysis::Op, variation::Parameter},
};
use scan2000_ssr::relays::Switch;

/// Datasheet of the FPGA: the highest current for which the voltage of a pin is given.
const PIN_LIMIT: f64 = 8e-3;
/// Datasheet of the relays: at least this current is recommended.
const RECOMMENDED: f64 = 5e-3;
/// Any relay is closed with this current (`IFT`, at 0.7 A and 25 °C).
const ALWAYS_CLOSED: f64 = 3e-3;
/// Any relay opens below this current (`IFC`, 25 °C). The typical value is 0.2 mA.
const ALWAYS_OPEN: f64 = 0.1e-3;

const RELAYS: [&str; 2] = ["/switch/hi", "/switch/lo"];

/// The currents of the two LEDs, by the voltages of their resistors. `dvf` is added to the voltages of the LEDs.
fn led_currents(drive: Drive, ohms: f64, dvf: [f64; 2]) -> [f64; 2] {
    let mut c = CircuitBuilder::new();
    let switch = c.instantiate_subcircuit(Named("switch", Switch));
    let gnd = switch.gnd;
    for node in [gnd, switch.a.hi, switch.a.lo, switch.b.hi, switch.b.lo] {
        ground(&mut c, node);
    }
    match drive {
        Drive::High { volts, pin_ohms } => {
            let high = c.add_node();
            source(&mut c, "pin", IndependentSource::voltage(volts), high, gnd);
            // Not zero, which is no resistor.
            resistor(&mut c, "pin_ohms", pin_ohms.max(1e-3), high, switch.control);
        }
        Drive::PullUp(amperes) => {
            let current = IndependentSource::current(amperes);
            source(&mut c, "pull_up", current, gnd, switch.control);
        }
    }
    let mut netlist = to_spice(c);
    for (relay, dvf) in RELAYS.into_iter().zip(dvf) {
        netlist = change(netlist, [relay], &[("dvf", dvf)]);
    }
    let resistors = ["/switch/r_hi", "/switch/r_lo"];
    for name in resistors {
        netlist = netlist.with_changed(name, Parameter::Value, ohms).unwrap();
    }
    let deck = netlist.deck();
    let currents = resistors.map(|name| deck.device_parameter(name, "i").unwrap());
    let op = Op::new().probes(currents.clone());
    let result = run(deck.analysis(&op)).unwrap().result(&op).unwrap();
    currents.map(|current| result.get(&current).unwrap().abs())
}

#[derive(Clone, Copy)]
enum Drive {
    High { volts: f64, pin_ohms: f64 },
    PullUp(f64),
}

/// A typical LED gets 4.2 mA to 5.3 mA: about the lowest current that is recommended. But the pin delivers more than the
/// 8 mA that its datasheet has a voltage for, whatever its resistance.
#[test]
fn typical() {
    let [strong, weak] = [0.0, PIN_OHMS].map(|pin_ohms| {
        let volts = V3V3;
        let drive = Drive::High { volts, pin_ohms };
        let [hi, lo] = led_currents(drive, 330.0, [0.0; 2]);
        assert_close("the other LED", hi, lo, 1e-9);
        println!("{pin_ohms} Ω: {:.2} mA, pin {:.2} mA", hi * 1e3, 2e3 * hi);
        hi
    });
    assert_close("strongest pin", strong, 5.25e-3, 0.1e-3);
    assert_close("weakest pin", weak, 4.1e-3, 0.1e-3);
    assert!((weak..strong).contains(&RECOMMENDED));
    assert!(2.0 * weak > PIN_LIMIT);
}

/// The supply that the FPGA is made for (3.14 V to 3.46 V), resistors of 5 % and the range of the LEDs, all at the wrong end.
/// The relays still close, with little margin. At the other end the pin delivers 13 mA.
#[test]
fn extremes() {
    let low = Drive::High {
        volts: V3V3 - 0.16,
        pin_ohms: PIN_OHMS,
    };
    let [low, _] = led_currents(low, 1.05 * 330.0, [0.16; 2]);
    let high = Drive::High {
        volts: V3V3 + 0.16,
        pin_ohms: 0.0,
    };
    let [high, _] = led_currents(high, 0.95 * 330.0, [-0.14; 2]);
    println!("{:.2} mA to {:.2} mA", low * 1e3, high * 1e3);
    assert!(low > ALWAYS_CLOSED, "{low}");
    assert_close("lowest", low, 3.2e-3, 0.15e-3);
    assert_close("highest", high, 6.3e-3, 0.2e-3);
}

/// Until the FPGA has its configuration, a pull-up of 11 µA to 128 µA (datasheet, page 3-3) is at each pin. Shared by two equal LEDs
/// it is too little for any relay. If all of it goes through one of them, as the voltages of the two are far apart, it is more than
/// the lowest `IFC`, but less than the typical one.
#[test]
fn before_the_configuration() {
    let pull_up = Drive::PullUp(128e-6);
    let [hi, lo] = led_currents(pull_up, 330.0, [0.0; 2]);
    assert!(hi.max(lo) < ALWAYS_OPEN, "{hi} {lo}");
    let [most, least] = led_currents(pull_up, 330.0, [-0.14, 0.16]);
    println!("{:.0} µA and {:.1} µA", most * 1e6, least * 1e6);
    assert!((ALWAYS_OPEN..0.2e-3).contains(&most), "{most}");
}
