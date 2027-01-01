//! What the simulations share. Nothing was measured: the models are in `models/parts.lib`, with their limits.
#![allow(dead_code)] // Not every test uses all of it.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    netlist::Netlist,
    parts::Part,
    spice::{IndependentSource, Simulation, SpiceDeck, SpiceNetlist},
};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Every part must have a model, and nothing may be odd about the netlist.
pub fn to_spice(bench: CircuitBuilder) -> SpiceNetlist {
    let netlist: Netlist = bench.build(&()).to_netlist().unwrap();
    let spice = netlist.to_spice().unwrap();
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
