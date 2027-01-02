//! What the simulations share. The models are in `models/parts.lib`, with their limits.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    netlist::DenyOptions,
    spice::{
        IndependentSource, Simulation, SimulationError, SpiceDeck, SpiceNetlist, devices::Resistor,
    },
};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// Every part must have a model or be left out on purpose, and nothing may be odd about the netlist.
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

/// Not one of the parts with a tolerance or a rating. It cannot have 0 Ω.
#[track_caller]
pub fn resistor(c: &mut CircuitBuilder, name: &str, ohms: f64, p: Node, n: Node) {
    let part = Resistor::new(ohms);
    c.instantiate_connected(Named(name, part), [(Resistor::P, p), (Resistor::N, n)]);
}

pub fn assert_close(what: &str, value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value}, expected {expected} ± {tolerance}"
    );
}
