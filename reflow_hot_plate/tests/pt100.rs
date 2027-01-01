//! The PT100 with its bridge, amplifier and filter: what the firmware makes of the voltage, over the tolerances too, with
//! long wires and with broken ones.
//!
//! The sensor is an ideal PT100. The converter of the microcontroller is ideal too, and has the 3.3 V of the bridge as its
//! reference, so that the supply does not matter.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    spice::{
        IndependentSource, SpiceDeck, SpiceNetlist,
        analysis::{Ac, Op},
        devices::Behavioral,
        variation::{Parameter, SampleResults, Samples},
    },
};
use reflow_hot_plate::control_board::temperature::Pt100;
use reflow_hot_plate_bench::common::{Error, assert_close, ground, name, run, source, to_spice};
use reflow_hot_plate_firmware::{RTD_OFFSET, rtd_celsius, rtd_temperature};

const SUPPLY: f64 = 3.3;

const A: f64 = 3.9083e-3;
const B: f64 = -5.775e-7;

/// The resistance of a PT100 (IEC 60751) from 0 °C, in ohms.
fn pt100(celsius: f64) -> f64 {
    100.0 * (1.0 + A * celsius + B * celsius * celsius)
}

/// A wire of the sensor that is broken.
const OPEN: f64 = 1e12;

struct Sensor {
    ohms: f64,
    /// The resistance of each wire. `[0.0; 3]` are wires without resistance.
    wires: [f64; 3],
}

impl Sensor {
    fn at(celsius: f64) -> Self {
        Sensor {
            ohms: pt100(celsius),
            wires: [0.0; 3],
        }
    }

    fn netlist(self) -> SpiceNetlist {
        let mut c = CircuitBuilder::new();
        let block = c.instantiate_subcircuit(Named("pt100", Pt100));
        ground(&mut c, block.gnd);
        let supply = IndependentSource::voltage(SUPPLY);
        source(&mut c, "supply", supply, block.v3v3, block.gnd);
        name(&mut c, block.out, "PT");

        let (hot, cold) = (c.add_node(), c.add_node());
        resistor(&mut c, "sensor", self.ohms, hot, cold);
        let ends = [hot, cold, cold];
        for (index, (end, contact)) in ends.into_iter().zip(block.wires).enumerate() {
            let wire = format!("wire{}", index + 1);
            resistor(&mut c, &wire, self.wires[index], end, contact);
        }
        // For the frequency response: a signal at the sensor.
        let signal = IndependentSource::current(0.0).with_ac(1e-3);
        source(&mut c, "signal", signal, block.wires[1], block.wires[0]);
        to_spice(c)
    }
}

/// Not one of the parts with a tolerance or a rating. ngspice does not take 0 Ω, so that is 1 µΩ.
#[track_caller]
fn resistor(c: &mut CircuitBuilder, name: &str, ohms: f64, p: Node, n: Node) {
    let part = Behavioral::new(["p", "n"], [format!("R1 p n {:e}", ohms.max(1e-6))]);
    let part = c.instantiate_part(Named(name, part));
    c.connect(part["p"], p);
    c.connect(part["n"], n);
}

/// The voltage at the pin of the microcontroller.
fn output(deck: SpiceDeck) -> Result<f64, Error> {
    let out = deck.voltage("/PT")?;
    let op = Op::new().probe(&out);
    Ok(run(deck.analysis(&op))?.result(&op)?.get(&out)?)
}

/// What the average of the samples is for this voltage, not rounded to the steps of the converter.
fn code(volts: f64) -> f32 {
    (volts / SUPPLY * 4095.0) as f32
}

/// The temperature by the firmware, without `RTD_OFFSET` and before it is made an integer.
fn firmware_temperature(volts: f64) -> f64 {
    f64::from(rtd_celsius(code(volts)).unwrap())
}

fn error(deck: SpiceDeck, celsius: f64) -> Result<f64, Error> {
    Ok(firmware_temperature(output(deck)?) - celsius)
}

/// With exact parts the circuit is right to 1 °C. It does not need the 5 °C that the firmware adds.
#[test]
fn nominal_reading() {
    for celsius in [25.0, 100.0, 150.0, 200.0, 250.0] {
        let volts = output(Sensor::at(celsius).netlist().deck()).unwrap();
        let error = firmware_temperature(volts) - celsius;
        println!("{celsius} °C: {volts:.3} V, error {error:+.2} °C");
        assert!(error.abs() < 1.0, "{celsius} °C: {error}");
    }
}

/// With resistors of 1 % and the limits of both amplifiers. The error is much larger than the 5 °C of `RTD_OFFSET`, which
/// can only be right for the board that it was found on.
#[test]
fn reading_over_the_tolerances() {
    for celsius in [25.0, 150.0, 235.0] {
        let netlist = Sensor::at(celsius).netlist();
        let evaluate = |deck| error(deck, celsius);
        let worst: SampleResults<f64> = Samples::nominal()
            .chain(Samples::one_at_a_time(&netlist))
            .run_with_worst_corners(&netlist, evaluate, &[&|&error| error])
            .unwrap();
        let random = Samples::monte_carlo(&netlist, 200, 1)
            .run(&netlist, evaluate)
            .unwrap();
        let (corners, draws) = (worst.stats(|&e| e), random.stats(|&e| e));
        let (low, high) = (draws.quantile(0.025), draws.quantile(0.975));
        println!(
            "{celsius} °C: worst {:+.1} to {:+.1} °C, 95 % of the random ones {low:+.1} to {high:+.1} °C",
            corners.min(),
            corners.max(),
        );
        // The firmware stops if the PT100 is more than 20 °C over the thermocouple, and its offsets make 10 °C of them.
        let over = random.values().filter(|&&error| error > 10.0).count();
        println!("    {over} of 200 more than 10 °C too high");
        for sensitivity in worst.sensitivities(|&e| e).iter().take(4) {
            println!("    {sensitivity}");
        }
        assert!(corners.min() <= draws.min() && draws.max() <= corners.max());
        let offset = f64::from(RTD_OFFSET);
        assert!(low < -offset && high > offset, "{low} {high}");
    }
}

/// The third wire does its work: with 1 Ω in each wire the reading changes by less than 1 °C. A sensor with two such wires
/// would be 2 Ω, or more than 5 °C, too high.
#[test]
fn wires_of_1_ohm() {
    for celsius in [25.0, 235.0] {
        let error_with = |wires| {
            let sensor = Sensor {
                wires,
                ..Sensor::at(celsius)
            };
            error(sensor.netlist().deck(), celsius).unwrap()
        };
        let change = error_with([1.0; 3]) - error_with([0.0; 3]);
        println!("{celsius} °C: {change:+.2} °C");
        assert!(change.abs() < 1.0, "{change}");
    }
}

/// The two poles are at 482 Hz, but together they have -3 dB at 310 Hz. The heater is switched at 100 Hz and the mains have
/// 50 Hz: the filter lets both through.
#[test]
fn filter() {
    let netlist = Sensor::at(150.0).netlist();
    let deck = netlist.deck();
    let out = deck.voltage("/PT").unwrap();
    let ac = Ac::decade(50, 1.0, 100e3).probe(&out);
    let result = run(deck.analysis(&ac)).unwrap().result(&ac).unwrap();
    let response = result.response(&out).unwrap();
    let db =
        |frequency| response.gain_at(frequency).unwrap().db - response.gain_at(1.0).unwrap().db;
    for frequency in [50.0, 100.0, 310.0, 482.0, 10e3] {
        println!("{frequency} Hz: {:.2} dB", db(frequency));
    }
    assert_close("50 Hz", db(50.0), -0.1, 0.05);
    assert_close("100 Hz", db(100.0), -0.4, 0.05);
    assert_close("310 Hz", db(310.0), -3.0, 0.1);
    assert_close("482 Hz", db(482.0), -6.0, 0.1);
    assert!(db(10e3) < -50.0);
}

/// A broken wire or a short circuit, for which the firmware has only one test: `RTD_PROBE_OPEN` below 1 °C.
#[test]
fn broken_wires() {
    let reading = |ohms, wires, swing: f64| {
        let mut netlist = Sensor { ohms, wires }.netlist();
        for amplifier in ["/pt100/amp", "/pt100/filter"] {
            let parameter = Parameter::Named("swing".into());
            netlist = netlist.with_changed(amplifier, parameter, swing).unwrap();
        }
        let volts = output(netlist.deck()).unwrap();
        (volts, firmware_temperature(volts))
    };
    let warm = pt100(150.0);
    let show = |what: &str, (volts, celsius): (f64, f64)| {
        println!("{what}: {volts:.3} V, {celsius:.1} °C");
        (volts, celsius)
    };

    // The upper end, far above what the firmware can hold in its 16 bits (327.67 °C).
    let (volts, celsius) = show("wire 1 broken", reading(warm, [OPEN, 0.0, 0.0], 25e-3));
    println!("    in 16 bits: {:.1} °C", in_16_bits(volts));
    println!("    at 3.3 V: {:.1} °C", in_16_bits(SUPPLY));
    assert!(volts > 3.2 && celsius > 600.0);
    assert!((30.0..60.0).contains(&in_16_bits(volts)));

    // The lower end. Whether the firmware notices depends on how near to 0 V the amplifiers get: it needs about 6 mV, and
    // the datasheets promise 25 mV.
    for (what, ohms, wires) in [
        ("wire 2 broken", warm, [0.0, OPEN, 0.0]),
        ("wire 3 broken", warm, [0.0, 0.0, OPEN]),
        ("short circuit", 0.0, [0.0; 3]),
    ] {
        let (_, celsius) = show(what, reading(ohms, wires, 25e-3));
        assert!((1.0..10.0).contains(&celsius));
        let (_, celsius) = show("    amplifiers to 2 mV", reading(ohms, wires, 2e-3));
        assert!(celsius < 1.0);
    }
}

/// What the firmware makes of this voltage, with `RTD_OFFSET` and in its 16 bits, in °C.
fn in_16_bits(volts: f64) -> f64 {
    f64::from(rtd_temperature(code(volts))) / 100.0
}
