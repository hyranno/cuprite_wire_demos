//! What the simulations share. The models of the parts are in `models/parts.lib`, with their limits.
#![allow(dead_code)] // Not every test uses all of it.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    netlist::DenyOptions,
    spice::{
        IndependentSource, Simulation, SimulationError, SpiceDeck, SpiceNetlist,
        devices::{Capacitor, Resistor},
    },
};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// The typical resistance of a pin of the nRF52840 (Product Specification v1.1, page 156): 2 mA at 0.4 V from the supply or from GND, with
/// the standard drive that the firmware uses. It allows 1 mA to 4 mA. That it is a resistance, and the same at all voltages,
/// is assumed.
pub const PIN_OHMS: f64 = 0.4 / 2e-3;
pub const PIN_OHMS_RANGE: [f64; 2] = [0.4 / 4e-3, 0.4 / 1e-3];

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
pub fn source(c: &mut CircuitBuilder, name: &str, source: IndependentSource, p: Node, n: Node) {
    let pins = [(IndependentSource::P, p), (IndependentSource::N, n)];
    c.instantiate_connected(Named(name, source), pins);
}

#[track_caller]
pub fn resistor(c: &mut CircuitBuilder, name: &str, ohms: f64, p: Node, n: Node) {
    let part = Resistor::new(ohms);
    c.instantiate_connected(Named(name, part), [(Resistor::P, p), (Resistor::N, n)]);
}

#[track_caller]
pub fn capacitor(c: &mut CircuitBuilder, name: &str, farads: f64, p: Node, n: Node) {
    let part = Capacitor::new(farads);
    c.instantiate_connected(Named(name, part), [(Capacitor::P, p), (Capacitor::N, n)]);
}

pub fn assert_close(what: &str, value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value}, expected {expected} ± {tolerance}"
    );
}

/// Where `f`, which rises or falls all the way from `low` to `high`, has the value `target`. The search is geometric, to 0.1 %.
pub fn solve(target: f64, mut low: f64, mut high: f64, f: impl Fn(f64) -> f64) -> f64 {
    let (at_low, at_high) = (f(low), f(high));
    assert!(
        (at_low < target) != (at_high < target),
        "{target} is not between {at_low} and {at_high}"
    );
    while high / low > 1.001 {
        let middle = (low * high).sqrt();
        if (f(middle) < target) == (at_low < target) {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low * high).sqrt()
}
