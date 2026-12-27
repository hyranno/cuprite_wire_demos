//! The board on the transformer, in steady state: the values of the table in the README of the original.

mod common;

use common::{Bench, Error, Load, PROTOTYPE_MAINS, assert_close, output, run, steady};
use cuprite_wire::spice::measure::Signal;
use linear_lab_psu::voltage_loop::R20_OF_THE_SCHEMATIC;

struct Steady {
    bus: Signal,
    negative: Signal,
    /// Above the negative output.
    reference: Signal,
    output: Signal,
}

fn simulate(bench: Bench) -> Result<Steady, Error> {
    let deck = bench.netlist().deck();
    let probes = [
        deck.voltage("/C_IN+")?,
        deck.voltage("/NEGATIVE")?,
        deck.voltage_between("/VREF", "/OUT-")?,
        output(&deck),
    ];
    let tran = steady().probes(probes.clone());
    let result = run(deck.analysis(&tran))?.result(&tran)?;
    let [bus, negative, reference, output] = probes.map(|probe| result.signal(&probe));
    Ok(Steady {
        bus: bus?,
        negative: negative?,
        reference: reference?,
        output: output?,
    })
}

/// The author has 34.5 V and -5.1 V in LTspice, and measured 34.43 V and -5.15 V.
#[test]
fn rails_without_load() {
    let steady = simulate(Bench::author()).unwrap();
    let (bus, negative) = (steady.bus.average(), steady.negative.average());
    let op_amps = steady.bus.max().value - steady.negative.min().value;
    println!("bus {bus:.2} V, negative {negative:.2} V, across U2 and U3 {op_amps:.1} V");
    assert_close("bus", bus, 34.5, 0.2);
    assert_close("negative", negative, -5.1, 0.2);
    // Below the 44 V that destroy an OP07, but above the 36 V that the datasheet recommends at most.
    assert!(op_amps > 36.0 && op_amps < 44.0);
}

/// The author measured a reference of 10.00 V, for 10.2 V calculated, and an output from 3 mV to 30.88 V.
#[test]
fn output_range() {
    let prototype = |voltage| {
        let bench = Bench {
            mains: PROTOTYPE_MAINS,
            zener: 5.2,
            voltage,
            ..Bench::author()
        };
        simulate(bench).unwrap()
    };
    let (lowest, highest) = (prototype(0.0), prototype(1.0));
    let reference = highest.reference.average();
    let (low, high) = (lowest.output.average(), highest.output.average());
    println!("reference {reference:.2} V, output {low:.4} V to {high:.2} V");
    assert_close("reference", reference, 10.0, 0.02);
    assert!(low.abs() < 0.01);
    assert_close("highest", high, 30.88, 0.2);
}

/// The Zener diode may have 4.8 V to 5.4 V, and gets only 1 mA, where it has less than at the 5 mA of its datasheet.
#[test]
fn reference_over_the_tolerance_of_the_zener() {
    let reference = |zener| {
        let bench = Bench {
            zener,
            ..Bench::author()
        };
        simulate(bench).unwrap().reference.average()
    };
    let [low, typical, high] = [4.8, 5.1, 5.4].map(reference);
    println!("{low:.2} V, {typical:.2} V, {high:.2} V");
    assert_close("low", low, 9.2, 0.05);
    assert_close("typical", typical, 9.8, 0.05);
    assert_close("high", high, 10.4, 0.05);
}

/// With R20 as it is in the schematic the output ends at a third of the 30 V.
#[test]
fn output_with_r20_of_the_schematic() {
    let bench = Bench {
        voltage: 1.0,
        r20: R20_OF_THE_SCHEMATIC,
        ..Bench::author()
    };
    let highest = simulate(bench).unwrap().output.average();
    println!("{highest:.2} V");
    assert_close("highest", highest, 11.03, 0.05);
}

/// 7 Ω at 12.17 V: the author has a bus of 29.46 V with 2.48 V of ripple, and 0.12 mV of it at the output.
#[test]
fn ripple_under_load() {
    let bench = Bench {
        load: Load::Resistor(7.0),
        ..Bench::author()
    };
    let steady = simulate(bench).unwrap();
    let (bus, ripple) = (steady.bus.average(), steady.bus.peak_to_peak());
    let output = steady.output.peak_to_peak();
    println!(
        "bus {bus:.2} V with {ripple:.2} V, output {:.3} mV",
        output * 1e3
    );
    assert_close("bus", bus, 29.46, 0.25);
    assert_close("ripple", ripple, 2.48, 0.15);
    assert!(output < 0.25e-3);
}

/// The prototype had 30.64 V on the bus at 1.72 A and about 12 V, measured with a multimeter.
#[test]
fn bus_of_the_prototype_under_load() {
    let bench = Bench {
        mains: PROTOTYPE_MAINS,
        load: Load::Resistor(7.0),
        ..Bench::author()
    };
    let bus = simulate(bench).unwrap().bus.average();
    println!("bus {bus:.2} V");
    assert_close("bus", bus, 30.64, 0.9);
}

/// The highest voltage without ripple at the output. The author calculates 22 V to 23 V at 3 A, from the lowest
/// voltage of the bus. The op-amp, the transistors and the shunt need more than that leaves.
#[test]
fn highest_voltage_under_load() {
    for (amperes, expected) in [(1.0, 26.3), (2.0, 22.9), (3.0, 19.7)] {
        let bench = Bench {
            voltage: 1.0,
            load: Load::Current(vec![(0.0, 0.0), (0.1, 0.0), (0.15, amperes)]),
            ..Bench::author()
        };
        let lowest = simulate(bench).unwrap().output.min().value;
        println!("{amperes} A: {lowest:.1} V");
        assert_close("highest", lowest, expected, 0.7);
    }
}
