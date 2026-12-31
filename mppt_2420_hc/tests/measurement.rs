//! What the microcontroller gets for a voltage and a current, compared with the factors that the firmware of the original
//! calculates back with: https://github.com/LibreSolar/charge-controller-firmware at 62287be,
//! `boards/libresolar/mppt_2420_hc/mppt_2420_hc.dts` and `drivers/daq/daq_stm32_rank.c`.

mod common;

use common::{V3V3, assert_close, ground, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, Waveform,
        analysis::{Dc, Tran},
        measure::Threshold,
    },
};
use mppt_2420_hc::{
    load_switch::LoadCurrent,
    measurement::{InductorCurrent, Voltage},
};

/// The firmware sets the reference of the ADC to 2.048 V, and the DAC to half of it.
const ADC_REFERENCE: f64 = 2.048;
/// Ohms: `multiplier` 1000 and `divider` 50 of `i-dcdc` and `i-load`.
const VOLTS_PER_AMPERE: f64 = 50.0 / 1000.0;

/// `multiplier` and `divider` of the firmware, and its highest voltage of the board (`hs-voltage-max`, `ls-voltage-max`).
#[test]
fn voltages() {
    for (lower, multiplier, divider, highest) in [
        ("2.2k", 102_200.0, 2_200.0, 90.0),
        ("5.6k", 105_600.0, 5_600.0, 32.0),
    ] {
        let mut c = CircuitBuilder::new();
        let block = c.instantiate_subcircuit(Named("divider", Voltage { lower }));
        ground(&mut c, block.gnd);
        let volts = IndependentSource::voltage(0.0);
        source(&mut c, "volts", volts, block.voltage, block.gnd);
        let deck = to_spice(c).deck();
        let out = deck.voltage(block.out).unwrap();
        let dc = Dc::new(&deck.source("/volts").unwrap(), 0.0, highest, 1.0).probe(&out);
        let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
        for (volts, out) in result.scale().iter().zip(result.get(&out).unwrap()) {
            assert_close("voltage", out * multiplier / divider, *volts, 1e-3);
        }
        let range = ADC_REFERENCE * multiplier / divider;
        println!("up to {range:.1} V, needs {highest} V");
        assert!(range > highest);
    }
}

/// Both directions, with a battery of 24 V. The ADC reaches only 20.48 A, and the board is for 20 A.
#[test]
fn inductor_current() {
    let mut c = CircuitBuilder::new();
    let block = c.instantiate_subcircuit(Named("sensor", InductorCurrent));
    ground(&mut c, block.gnd);
    let half = ADC_REFERENCE / 2.0;
    source(
        &mut c,
        "v3v3",
        IndependentSource::voltage(V3V3),
        block.v3v3,
        block.gnd,
    );
    source(
        &mut c,
        "dac",
        IndependentSource::voltage(half),
        block.reference,
        block.gnd,
    );
    source(
        &mut c,
        "battery",
        IndependentSource::voltage(28.8),
        block.battery,
        block.gnd,
    );
    source(
        &mut c,
        "coil",
        IndependentSource::current(0.0),
        block.gnd,
        block.inductor,
    );
    let deck = to_spice(c).deck();
    let out = deck.voltage(block.out).unwrap();
    let dc = Dc::new(&deck.source("/coil").unwrap(), -20.0, 20.0, 1.0).probe(&out);
    let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
    for (amperes, out) in result.scale().iter().zip(result.get(&out).unwrap()) {
        assert!((0.0..ADC_REFERENCE).contains(out), "{out}");
        assert_close("current", (out - half) / VOLTS_PER_AMPERE, *amperes, 0.01);
    }
    assert_close("range", half / VOLTS_PER_AMPERE, 20.48, 1e-9);
}

/// The load current for the ADC, and where the comparator COMP2 trips: between 53 A and 55 A, by the tolerance of its
/// reference (1.202 V to 1.242 V). A note in the original calculates with another resistor: see `differences.md`.
#[test]
fn load_current() {
    let bench = |waveform| {
        let mut c = CircuitBuilder::new();
        let block = c.instantiate_subcircuit(Named("sensor", LoadCurrent));
        ground(&mut c, block.gnd);
        source(
            &mut c,
            "v3v3",
            IndependentSource::voltage(V3V3),
            block.v3v3,
            block.gnd,
        );
        source(
            &mut c,
            "battery",
            IndependentSource::voltage(13.0),
            block.battery,
            block.gnd,
        );
        let load = IndependentSource::current(0.0);
        let load = match waveform {
            Some(waveform) => load.with_waveform(waveform),
            None => load,
        };
        source(&mut c, "load", load, block.supply, block.gnd);
        let deck = to_spice(c).deck();
        let out = deck.voltage(block.out).unwrap();
        let fast = deck.voltage(block.fast).unwrap();
        (deck, out, fast)
    };

    let (deck, out, fast) = bench(None);
    let dc =
        Dc::new(&deck.source("/load").unwrap(), 0.0, 60.0, 0.5).probes([out.clone(), fast.clone()]);
    let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
    for (amperes, out) in result.scale().iter().zip(result.get(&out).unwrap()) {
        if (1.0..=40.0).contains(amperes) {
            assert!(*out < ADC_REFERENCE, "{out}");
            assert_close("current", out / VOLTS_PER_AMPERE, *amperes, 1e-3 * amperes);
        }
    }
    let fast_signal = result.signal(&fast).unwrap();
    let trips = [1.202, 1.242].map(|volts| {
        fast_signal
            .first_crossing(Threshold::rising(volts))
            .unwrap()
    });
    println!("COMP2 trips from {:.1} A to {:.1} A", trips[0], trips[1]);
    assert_close("lowest trip", trips[0], 53.3, 0.2);
    assert_close("highest trip", trips[1], 55.1, 0.2);

    // A short circuit of 100 A after 10 A.
    let step = Waveform::Pwl(vec![(0.0, 10.0), (0.1e-3, 10.0), (0.101e-3, 100.0)]);
    let (deck, _, fast) = bench(Some(step));
    let tran = Tran::new(0.1e-6, 0.4e-3).with_max_step(0.5e-6).probe(&fast);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let fast = result.signal(&fast).unwrap();
    let delay = fast.first_crossing(Threshold::rising(1.242)).unwrap() - 0.1e-3;
    println!("and {:.0} µs after a step to 100 A", delay * 1e6);
    assert!((20e-6..100e-6).contains(&delay), "{delay}");
}
