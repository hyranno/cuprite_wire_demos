//! The models in the circuits that their datasheets measure with.

mod common;

use common::{assert_close, capacitor, ground, resistor, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    spice::{
        IndependentSource, Waveform,
        analysis::{Ac, Dc, Tran},
        measure::Threshold,
    },
};
use shrike_analog::parts::{D1n4148w, Mcp6004, Tlv3202};

fn step(from: f64, to: f64, delay: f64, rise: f64) -> IndependentSource {
    IndependentSource::voltage(from).with_waveform(Waveform::Pwl(vec![
        (0.0, from),
        (delay, from),
        (delay + rise, to),
    ]))
}

/// The first amplifier as a follower, with 10 kΩ to half of the supply and 60 pF. The others follow the same input.
fn follower(
    supply: f64,
    input: IndependentSource,
    swing: Option<&str>,
) -> (CircuitBuilder, Node, Node) {
    let mut c = CircuitBuilder::new();
    let part = Mcp6004::new().with_spice_params(swing.map(|volts| ("swing", volts)));
    let amps = c.instantiate_part(Named("amps", part));
    let (gnd, inp, out) = (amps["11"], amps["3"], amps["1"]);
    ground(&mut c, gnd);
    source(
        &mut c,
        "supply",
        IndependentSource::voltage(supply),
        amps["4"],
        gnd,
    );
    source(&mut c, "input", input, inp, gnd);
    for (out, inn, inp) in [
        ("1", "2", "3"),
        ("7", "6", "5"),
        ("8", "9", "10"),
        ("14", "13", "12"),
    ] {
        c.connect(amps[out], amps[inn]);
        c.connect(amps[inp], amps["3"]);
    }
    let middle = c.add_node();
    source(
        &mut c,
        "middle",
        IndependentSource::voltage(supply / 2.0),
        middle,
        gnd,
    );
    resistor(&mut c, "load", 10e3, out, middle);
    capacitor(&mut c, "c_load", 60e-12, out, gnd);
    (c, inp, out)
}

/// 1 MHz, and 0.6 V/µs.
#[test]
fn amplifier_speed() {
    let input = IndependentSource::voltage(2.5).with_ac(1.0);
    let (c, _, out) = follower(5.0, input, None);
    let deck = to_spice(c).deck();
    let out = deck.voltage(out).unwrap();
    let ac = Ac::decade(50, 1e3, 10e6).probe(&out);
    let result = run(deck.analysis(&ac)).unwrap().result(&ac).unwrap();
    let gain = result.response(&out).unwrap().gain_at(1e6).unwrap().db;
    assert_close("gain at 1 MHz", gain, -3.0, 0.3);

    let (c, _, out) = follower(5.0, step(0.5, 4.5, 1e-6, 1e-8), None);
    let deck = to_spice(c).deck();
    let out = deck.voltage(out).unwrap();
    let tran = Tran::new(1e-8, 15e-6).with_max_step(5e-8).probe(&out);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let out = result.signal(&out).unwrap();
    let time = |volts| out.first_crossing(Threshold::rising(volts)).unwrap();
    assert_close("slew rate", 2.0 / (time(3.5) - time(1.5)), 0.6e6, 0.01e6);
}

/// 25 mV from the supplies at the worst, and about 11 mV with 40 Ω.
#[test]
fn amplifier_output_range() {
    for (swing, expected, tolerance) in [(None, 11.5e-3, 1.5e-3), (Some("14m"), 25e-3, 1.5e-3)] {
        let (c, _, out) = follower(5.5, IndependentSource::voltage(0.0), swing);
        let deck = to_spice(c).deck();
        let out = deck.voltage(out).unwrap();
        let dc = Dc::new(&deck.source("/input").unwrap(), 0.0, 5.5, 0.05).probe(&out);
        let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
        let out = result.signal(&out).unwrap();
        assert_close("low", out.value_at(0.0).unwrap(), expected, tolerance);
        assert_close(
            "high",
            5.5 - out.value_at(5.5).unwrap(),
            expected,
            tolerance,
        );
        assert_close("middle", out.value_at(2.75).unwrap(), 2.75, 1e-4);
    }
}

/// Figure 2-20, and the forward and the reverse current of the 1N4148W.
#[test]
fn diodes() {
    let (c, _, _) = follower(5.0, IndependentSource::voltage(0.0), None);
    let deck = to_spice(c).deck();
    let current = deck.current("/input").unwrap();
    let dc = Dc::new(&deck.source("/input").unwrap(), -0.7, 0.0, 0.01).probe(&current);
    let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
    // Four inputs.
    let input = result.signal(&current).unwrap().value_at(-0.7).unwrap() / 4.0;
    assert_close("input at -0.7 V", input, 1e-3, 0.2e-3);

    let mut c = CircuitBuilder::new();
    let diode = c.instantiate_part(Named("diode", D1n4148w::new()));
    ground(&mut c, diode.k);
    source(
        &mut c,
        "volts",
        IndependentSource::voltage(0.0),
        diode.a,
        diode.k,
    );
    let deck = to_spice(c).deck();
    let current = deck.current("/volts").unwrap();
    let dc = Dc::new(&deck.source("/volts").unwrap(), -5.0, 0.9, 0.01).probe(&current);
    let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
    let current = result.signal(&current).unwrap();
    for (volts, amperes) in [(0.48, 0.1e-3), (0.72, 10e-3), (0.9, 100e-3), (-5.0, -14e-9)] {
        let value = -current.value_at(volts).unwrap();
        assert_close("1N4148W", value, amperes, 0.25 * f64::abs(amperes));
    }
}

/// 47 ns with 20 mV of overdrive, and a loss of about 0.2 V at 4 mA.
#[test]
fn comparator() {
    for (from, to) in [(-0.1, 0.02), (0.1, -0.02)] {
        let mut c = CircuitBuilder::new();
        let part = c.instantiate_part(Named("comparators", Tlv3202::new()));
        let (gnd, reference, input, out) = (part["4"], part["2"], part["3"], part["1"]);
        ground(&mut c, gnd);
        source(
            &mut c,
            "supply",
            IndependentSource::voltage(3.3),
            part["8"],
            gnd,
        );
        source(
            &mut c,
            "reference",
            IndependentSource::voltage(1.65),
            reference,
            gnd,
        );
        let input_step = step(1.65 + from, 1.65 + to, 100e-9, 1e-10);
        source(&mut c, "input", input_step, input, gnd);
        // The other one does the same.
        c.connect(part["6"], reference);
        c.connect(part["5"], input);
        for (name, out) in [("a", part["1"]), ("b", part["7"])] {
            capacitor(&mut c, &format!("c_{name}"), 15e-12, out, gnd);
            let ohms = (3.3 - 0.2) / 4e-3;
            resistor(&mut c, &format!("r_{name}"), ohms, out, gnd);
        }
        let deck = to_spice(c).deck();
        let out = deck.voltage(out).unwrap();
        let tran = Tran::new(1e-10, 300e-9).with_max_step(1e-9).probe(&out);
        let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
        let out = result.signal(&out).unwrap();
        let (edge, high) = if to > 0.0 {
            (Threshold::rising(1.55), 290e-9)
        } else {
            (Threshold::falling(1.55), 90e-9)
        };
        let delay = out.first_crossing(edge).unwrap() - 100e-9;
        // From the start of the edge in the datasheet; here it is to its middle.
        assert_close("delay", delay, 48e-9, 3e-9);
        assert_close("high", out.value_at(high).unwrap(), 3.1, 0.02);
    }
}
