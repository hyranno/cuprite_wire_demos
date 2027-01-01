//! What the simulations share. The models are in `models/parts.lib`, with their limits.
#![allow(dead_code)] // Not every test uses all of it.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    spice::{
        IndependentSource, Simulation, SpiceDeck, SpiceNetlist, Waveform, devices::Behavioral,
        stress::StressReport,
    },
};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// The supply of the pins of the microcontroller.
pub const V3V3: f64 = 3.3;

/// Every part must have a model or be left out on purpose, and nothing may be odd about the netlist.
pub fn to_spice(bench: CircuitBuilder) -> SpiceNetlist {
    let spice = bench.build(&()).to_netlist().unwrap().to_spice().unwrap();
    assert!(spice.warnings().is_empty(), "{:?}", spice.warnings());
    spice
}

/// Runs ngspice, and takes a warning as an error.
pub fn run(deck: SpiceDeck) -> Result<Simulation, Error> {
    let simulation = deck.run()?;
    match simulation.warnings() {
        [] => Ok(simulation),
        warnings => Err(format!("{warnings:?} {:?}", simulation.warning_nodes()).into()),
    }
}

#[track_caller]
pub fn ground(c: &mut CircuitBuilder, node: Node) {
    c.label(node, NetLabel::global("GND"));
}

#[track_caller]
pub fn name(c: &mut CircuitBuilder, node: Node, name: &str) {
    c.label(node, NetLabel::local(name));
}

#[track_caller]
pub fn source(c: &mut CircuitBuilder, name: &str, source: IndependentSource, p: Node, n: Node) {
    let source = c.instantiate_part(Named(name, source));
    c.connect(source[IndependentSource::P], p);
    c.connect(source[IndependentSource::N], n);
}

/// A part of the test bench given by lines of SPICE, between the nodes `p` and `n`.
#[track_caller]
pub fn lines<const N: usize>(
    c: &mut CircuitBuilder,
    name: &str,
    lines: [String; N],
    p: Node,
    n: Node,
) {
    let part = c.instantiate_part(Named(name, Behavioral::new(["p", "n"], lines)));
    c.connect(part["p"], p);
    c.connect(part["n"], n);
}

#[track_caller]
pub fn resistor(c: &mut CircuitBuilder, name: &str, ohms: f64, p: Node, n: Node) {
    lines(c, name, [format!("R1 p n {ohms}")], p, n);
}

/// A voltage behind a resistance.
#[track_caller]
pub fn supply(c: &mut CircuitBuilder, name: &str, volts: f64, ohms: f64, p: Node, n: Node) {
    let supply = [format!("V1 i n {volts}"), format!("R1 p i {ohms}")];
    lines(c, name, supply, p, n);
}

/// A pin of the microcontroller that is high for `width` seconds of each `period`, from the time `delay` on.
pub fn pulses(delay: f64, width: f64, period: f64) -> IndependentSource {
    IndependentSource::voltage(0.0).with_waveform(Waveform::Pulse {
        initial: 0.0,
        pulsed: V3V3,
        delay,
        rise: 5e-9,
        fall: 5e-9,
        width,
        period,
    })
}

/// Exactly these parts are over a limit: another one is an error, and so is one that is not any more.
pub fn assert_over(report: &StressReport, expected: &[&str]) {
    let mut over: Vec<_> = report
        .violations()
        .map(|item| item.instance.as_str())
        .collect();
    over.sort();
    assert_eq!(over, expected, "{report}");
}

pub fn assert_close(what: &str, value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value}, expected {expected} ± {tolerance}"
    );
}
