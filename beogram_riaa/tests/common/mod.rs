//! What the simulations share. Nothing was measured: the models are in `models/parts.lib`, with their limits.
#![allow(dead_code)] // Not every test uses all of it.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    netlist::DenyOptions,
    parts::Part,
    spice::{IndependentSource, Simulation, SimulationError, SpiceDeck, SpiceNetlist},
};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Every part must have a model, and nothing may be odd about the netlist.
pub fn to_spice(bench: CircuitBuilder) -> SpiceNetlist {
    let netlist = bench.build(&()).to_netlist().unwrap();
    let netlist = netlist.deny_warnings(&DenyOptions::default()).unwrap();
    netlist.to_spice().unwrap().deny_warnings().unwrap()
}

/// Runs ngspice, and takes a warning as an error.
pub fn run(deck: SpiceDeck) -> Result<Simulation, SimulationError> {
    deck.run()?.deny_warnings()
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
    let pins = [(IndependentSource::P, p), (IndependentSource::N, n)];
    c.instantiate_connected(Named(name, source), pins);
}

/// A part of the test bench with pins 1 and 2.
#[track_caller]
pub fn load(c: &mut CircuitBuilder, name: &str, part: impl Part, p1: Node, p2: Node) {
    beogram_riaa::parts::between(c, name, part, p1, p2);
}

pub fn assert_close(what: &str, value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value}, expected {expected} ± {tolerance}"
    );
}
