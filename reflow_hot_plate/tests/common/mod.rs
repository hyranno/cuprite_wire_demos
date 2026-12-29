//! What the simulations share. The models are in `models/parts.lib`, with their limits.
#![allow(dead_code)] // Not every test uses all of it.

pub mod firmware;

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    spice::{IndependentSource, Simulation, SpiceDeck, SpiceNetlist},
};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Every part must have a model or be left out on purpose, and nothing may be odd about the netlist.
pub fn to_spice(bench: CircuitBuilder) -> SpiceNetlist {
    let spice = bench.build(&()).to_netlist().unwrap().to_spice().unwrap();
    assert!(spice.warnings().is_empty(), "{:?}", spice.warnings());
    spice
}

/// Runs ngspice, and takes a warning as an error.
pub fn run(deck: SpiceDeck) -> Result<Simulation, Error> {
    without_warnings(deck.run()?)
}

/// As [`run`], for the result of a simulation that ran in another way.
pub fn without_warnings(simulation: Simulation) -> Result<Simulation, Error> {
    match simulation.warnings() {
        [] => Ok(simulation),
        warnings => Err(format!("{warnings:?} {:?}", simulation.warning_nodes()).into()),
    }
}

pub fn ground(c: &mut CircuitBuilder, node: Node) {
    c.label(node, NetLabel::global("GND"));
}

pub fn name(c: &mut CircuitBuilder, node: Node, name: &str) {
    c.label(node, NetLabel::local(name));
}

pub fn source(c: &mut CircuitBuilder, name: &str, source: IndependentSource, p: Node, n: Node) {
    let source = c.instantiate_part(Named(name, source));
    c.connect(source[IndependentSource::P], p);
    c.connect(source[IndependentSource::N], n);
}

pub fn assert_close(what: &str, value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value}, expected {expected} ± {tolerance}"
    );
}
