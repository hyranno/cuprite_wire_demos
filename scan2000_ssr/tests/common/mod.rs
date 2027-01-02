//! What the simulations share. The model of the relays is in `models/parts.lib`, with its limits.
#![allow(dead_code)] // Not every test uses all of it.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    netlist::DenyOptions,
    spice::{
        IndependentSource, Simulation, SimulationError, SpiceDeck, SpiceNetlist, devices::Resistor,
        variation::Parameter,
    },
};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// The supply of the FPGA, which is the voltage of its pins without load.
pub const V3V3: f64 = 3.3;
/// The highest resistance of a pin of the FPGA that is high. The datasheet (Lattice FPGA-DS-02029 4.3, page 27) has no typical value, only
/// that at most 0.4 V are lost at 8 mA.
pub const PIN_OHMS: f64 = 0.4 / 8e-3;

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

/// Changes parameters of the model of these relays.
pub fn change<'a>(
    mut netlist: SpiceNetlist,
    relays: impl IntoIterator<Item = &'a str>,
    parameters: &[(&str, f64)],
) -> SpiceNetlist {
    for relay in relays {
        for (name, value) in parameters {
            let parameter = Parameter::Named((*name).into());
            netlist = netlist.with_changed(relay, parameter, *value).unwrap();
        }
    }
    netlist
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

pub fn assert_close(what: &str, value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value}, expected {expected} ± {tolerance}"
    );
}
