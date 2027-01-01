//! One channel opens and another one closes. Assumed: the two inputs are voltages without resistance, which is the worst case.

mod common;

use common::{PIN_OHMS, V3V3, assert_close, change, ground, resistor, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{IndependentSource, Waveform, analysis::Tran, measure::Signal, run_cases},
};
use scan2000_ssr::relays::Switch;

/// Between the two inputs.
const VOLTS: f64 = 10.0;
/// Datasheet of the relays: the highest current, for ever and for 100 ms.
const CONTINUOUS: f64 = 0.7;
const PULSED: f64 = 2.1;

const START: f64 = 0.5e-3;

#[derive(Debug, Clone, Copy)]
struct Case {
    /// Of the pins of the FPGA: see `tests/drive.rs`.
    pin_ohms: f64,
    /// Between the end of one control signal and the start of the other.
    gap: f64,
    /// Of the channel that opens.
    toff: f64,
    /// Of the channel that closes.
    ton: f64,
}

struct Overlap {
    /// How long more than 10 mA flow from one input to the other.
    time: f64,
    peak: f64,
}

fn simulate(case: &Case) -> Result<Overlap, common::Error> {
    let end = START + case.gap + 3e-3;
    let mut c = CircuitBuilder::new();
    let first = c.instantiate_subcircuit(Named("first", Switch));
    let second = c.instantiate_subcircuit(Named("second", Switch));
    let gnd = first.gnd;
    c.connect(second.gnd, gnd);
    c.connect_interface(&first.b, &second.b);
    // The multimeter, with its LO at GND.
    ground(&mut c, gnd);
    c.connect(first.b.lo, gnd);
    resistor(&mut c, "meter", 10e6, first.b.hi, first.b.lo);

    let edge =
        |time: f64, from, to| Waveform::Pwl(vec![(0.0, from), (time, from), (time + 1e-7, to)]);
    for (name, switch, waveform, volts) in [
        ("first", &first, edge(START, V3V3, 0.0), VOLTS),
        ("second", &second, edge(START + case.gap, 0.0, V3V3), 0.0),
    ] {
        let pin = c.add_node();
        let drive = IndependentSource::voltage(0.0).with_waveform(waveform);
        source(&mut c, &format!("pin_{name}"), drive, pin, gnd);
        let resistance = format!("pin_ohms_{name}");
        resistor(&mut c, &resistance, case.pin_ohms, pin, switch.control);
        let volts = IndependentSource::voltage(volts);
        source(
            &mut c,
            &format!("input_{name}"),
            volts,
            switch.a.hi,
            switch.a.lo,
        );
    }
    let netlist = change(
        to_spice(c),
        ["/first/hi", "/first/lo"],
        &[("toff", case.toff)],
    );
    let netlist = change(netlist, ["/second/hi", "/second/lo"], &[("ton", case.ton)]);
    let deck = netlist.deck();
    let current = deck.current("/input_second").unwrap();
    let tran = Tran::new(1e-6, end).with_max_step(1e-6).probe(&current);
    let result = run(deck.analysis(&tran))?.result(&tran)?;
    let current = result.signal(&current)?;
    let size: Vec<f64> = current
        .values()
        .iter()
        .map(|amperes| amperes.abs())
        .collect();
    let conducts = size.iter().map(|amperes| f64::from(*amperes > 10e-3));
    let conducts = Signal::new(current.scale().to_vec(), conducts.collect())?;
    Ok(Overlap {
        time: conducts.integral(),
        peak: size.into_iter().fold(0.0, f64::max),
    })
}

const TYPICAL: Case = Case {
    pin_ohms: 1e-3,
    gap: 0.0,
    toff: 0.14e-3,
    ton: 0.13e-3,
};

/// Both at once. A typical relay closes about as fast as another one opens: the two inputs do not meet if the pins of the FPGA are
/// weak, and do for some microseconds if they are strong. But if the one that opens takes the 0.5 ms that its datasheet
/// allows, they are connected for more than 0.3 ms, by nothing but four relays.
#[test]
fn at_once() {
    let weak = Case {
        pin_ohms: PIN_OHMS,
        ..TYPICAL
    };
    let slow = Case {
        toff: 0.5e-3,
        ..TYPICAL
    };
    let results = run_cases(&[weak, TYPICAL, slow], simulate).unwrap();
    for Overlap { time, peak } in &results {
        println!("{:.0} µs, up to {peak:.2} A", time * 1e6);
    }
    let [weak, typical, slow] = &results[..] else {
        unreachable!()
    };
    assert_eq!(weak.time, 0.0);
    assert!((1e-6..30e-6).contains(&typical.time), "{}", typical.time);
    assert!((0.3e-3..0.4e-3).contains(&slow.time), "{}", slow.time);
    // 0.9 Ω of each relay.
    assert_close("current", slow.peak, VOLTS / 3.6, 0.05);
    assert!(slow.peak > PULSED);
    // So it is the difference of the inputs that matters.
    let harmless = CONTINUOUS * VOLTS / slow.peak;
    println!("{harmless:.1} V make {CONTINUOUS} A");
    assert_close("harmless difference", harmless, 2.5, 0.1);
}

/// One command to open and another one to close. In the recordings of the original, the two strobes of one command of a DMM6500 are at least
/// 3.75 ms apart, so two commands are too. Then even the slowest relay is open before the other one closes.
#[test]
fn one_after_the_other() {
    let case = Case {
        gap: 3.75e-3,
        toff: 0.5e-3,
        ..TYPICAL
    };
    let overlap = simulate(&case).unwrap();
    assert_eq!(overlap.time, 0.0, "{}", overlap.peak);
}
