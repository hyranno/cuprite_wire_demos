//! The model of the power MOSFETs in the circuits that its datasheet measures with.

mod common;

use common::{assert_close, ground, name, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        Ammeter, IndependentSource, Waveform,
        analysis::{Op, Tran},
        measure::Threshold,
    },
};
use mppt_2420_hc::parts::PowerMosfet;

/// The datasheet: 3.9 mΩ (at most 4.5 mΩ) with 10 V at the gate, 64 A.
#[test]
fn on_resistance() {
    let mut c = CircuitBuilder::new();
    let q = c.instantiate_part(Named("q", PowerMosfet::new()));
    ground(&mut c, q.s);
    source(&mut c, "gate", IndependentSource::voltage(10.0), q.g, q.s);
    source(&mut c, "drain", IndependentSource::current(64.0), q.s, q.d);
    let deck = to_spice(c).deck();
    let drain = deck.voltage(q.d).unwrap();
    let op = Op::new().probe(&drain);
    let ohms = run(deck.analysis(&op))
        .unwrap()
        .result(&op)
        .unwrap()
        .get(&drain)
        .unwrap()
        / 64.0;
    println!("{:.2} mΩ", ohms * 1e3);
    assert_close("on-resistance", ohms, 3.9e-3, 0.3e-3);
}

/// 64 A from 50 V, and a constant current into the gate. The datasheet has 88 nC from 0 V to 10 V, 16 nC of them while the
/// voltage falls, and a plateau of 4.4 V.
#[test]
fn gate_charge() {
    const GATE_CURRENT: f64 = 10e-3;
    let mut c = CircuitBuilder::new();
    let q = c.instantiate_part(Named("q", PowerMosfet::new()));
    ground(&mut c, q.s);
    let step = Waveform::Pwl(vec![(0.0, 0.0), (0.1e-6, 0.0), (0.11e-6, GATE_CURRENT)]);
    let gate = IndependentSource::current(0.0).with_waveform(step);
    source(&mut c, "gate", gate, q.s, q.g);
    common::resistor(&mut c, "gate_dc", 1e6, q.g, q.s);
    // The current of the load goes through a diode until the MOSFET takes it.
    let clamp = c.add_node();
    source(
        &mut c,
        "supply",
        IndependentSource::voltage(50.0),
        clamp,
        q.s,
    );
    let load = [
        "I1 p n 64".to_string(),
        "D1 n p ideal".to_string(),
        ".model ideal D(Is=1e-9 N=0.1)".to_string(),
    ];
    common::lines(&mut c, "load", load, clamp, q.d);
    name(&mut c, q.g, "GATE");
    name(&mut c, q.d, "DRAIN");

    let deck = to_spice(c).deck();
    let (gate, drain) = (deck.voltage(q.g).unwrap(), deck.voltage(q.d).unwrap());
    let tran = Tran::new(10e-9, 12e-6)
        .with_max_step(10e-9)
        .probes([gate.clone(), drain.clone()]);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let (gate, drain) = (
        result.signal(&gate).unwrap(),
        result.signal(&drain).unwrap(),
    );
    let time = |signal: &cuprite_wire::spice::measure::Signal, threshold| {
        signal.first_crossing(threshold).unwrap()
    };
    let full = time(&gate, Threshold::rising(10.0)) - 0.11e-6;
    let falls = time(&drain, Threshold::falling(45.0));
    let fallen = time(&drain, Threshold::falling(2.0));
    let plateau = gate.value_at((falls + fallen) / 2.0).unwrap();
    let (total, miller) = (full * GATE_CURRENT, (fallen - falls) * GATE_CURRENT);
    println!(
        "{:.0} nC, {:.0} nC of them at the plateau of {plateau:.2} V",
        total * 1e9,
        miller * 1e9
    );
    assert_close("gate charge", total, 88e-9, 9e-9);
    assert_close("charge of the plateau", miller, 16e-9, 4e-9);
    assert_close("plateau", plateau, 4.4, 0.2);
}

/// 64 A in the body diode, then the current falls by 100 A/µs until the diode blocks 50 V. The datasheet has 0.9 V and
/// 140 nC, of which the capacitances alone need 117 nC (`Qoss`).
#[test]
fn body_diode() {
    let mut c = CircuitBuilder::new();
    let q = c.instantiate_part(Named("q", PowerMosfet::new()));
    ground(&mut c, q.s);
    source(&mut c, "gate", IndependentSource::voltage(0.0), q.g, q.s);
    // An inductor of 0.5 µH with 50 V makes 100 A/µs. The switch and the source of the current are ideal.
    let line = [
        "V1 v n PULSE(0 1 0.2u 1n 1n 1 2)".to_string(),
        "S1 h p v n sw".to_string(),
        "R1 h s 1u".to_string(),
        "V2 s x 50".to_string(),
        "L1 x n 0.5u".to_string(),
        "I1 p n 64".to_string(),
        ".model sw SW(VT=0.5 VH=0 RON=1m ROFF=1e6)".to_string(),
    ];
    let anode = c.add_node();
    let meter = c.instantiate_part(Named("meter", Ammeter));
    c.connect(meter[Ammeter::P], anode);
    c.connect(meter[Ammeter::N], q.d);
    common::lines(&mut c, "test", line, anode, q.s);
    let deck = to_spice(c).deck();
    let drain = deck.voltage(q.d).unwrap();
    let current = deck.current("/meter").unwrap();
    let tran = Tran::new(1e-9, 2e-6)
        .with_max_step(1e-9)
        .probes([drain.clone(), current.clone()]);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let forward = -result.signal(&drain).unwrap().value_at(0.1e-6).unwrap();
    // Until the voltage at the drain gets to 50 V.
    let current = result.signal(&current).unwrap();
    let zero = current.first_crossing(Threshold::rising(0.0)).unwrap();
    let blocks = result
        .signal(&drain)
        .unwrap()
        .first_crossing(Threshold::rising(50.0))
        .unwrap();
    let charge = current.window(zero..blocks).unwrap().integral();
    println!("{forward:.2} V, {:.0} nC", charge * 1e9);
    assert_close("forward voltage", forward, 0.9, 0.06);
    assert_close("charge", charge, 140e-9, 40e-9);
}
