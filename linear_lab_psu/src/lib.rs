//! The linear laboratory power supply of Paweł Matecki, 0-30 V and 0-3 A, rewritten with cuprite_wire. An
//! unofficial rewrite: see `NOTICE`.

pub mod connectors;
pub mod current_loop;
pub mod output;
pub mod parts;
pub mod reference;
pub mod supply;
pub mod voltage_loop;

use cuprite_wire::{
    circuit::{BuiltCircuit, CircuitBuilder, Named, References},
    naming::NetLabel,
};

use connectors::{ConnectorPorts, Connectors};
use current_loop::CurrentLoop;
use output::Output;
use reference::Reference;
use supply::Supply;
use voltage_loop::{R20_OF_THE_SCHEMATIC, VoltageLoop};

/// The whole board, with the references of the original.
pub fn board() -> BuiltCircuit {
    let (circuit, _) = circuit(R20_OF_THE_SCHEMATIC);
    circuit.build(&()).with_references(references())
}

/// The table `[refs]` of `refs.toml`, which the comparison with the original reads too.
fn references() -> References {
    let config: toml::Table = include_str!("../refs.toml").parse().expect("valid TOML");
    let refs = config["refs"].as_table().expect("[refs] is a table");
    refs.iter()
        .map(|(path, reference)| (path, reference.as_str().expect("a reference is a string")))
        .collect()
}

/// The board without references, and the nets at its connectors: the simulations add there what is outside of it. They
/// also run it with the other value of R20 (`r_upper`).
pub fn circuit(r_upper: &'static str) -> (CircuitBuilder, ConnectorPorts) {
    let mut board = CircuitBuilder::new();
    let connectors = board.instantiate_subcircuit(Named("connectors", Connectors));
    let supply = board.instantiate_subcircuit(Named("supply", Supply));
    let reference = board.instantiate_subcircuit(Named("reference", Reference));
    let current = board.instantiate_subcircuit(Named("current_loop", CurrentLoop));
    let voltage = board.instantiate_subcircuit(Named("voltage_loop", VoltageLoop { r_upper }));
    let output = board.instantiate_subcircuit(Named("output", Output));
    for (a, b) in [
        (supply.ac1, connectors.ac1),
        (supply.ac2, connectors.ac2),
        (connectors.gnd, supply.gnd),
        (current.gnd, supply.gnd),
        (output.gnd, supply.gnd),
        (reference.bus, supply.bus),
        (current.bus, supply.bus),
        (voltage.bus, supply.bus),
        (output.bus, supply.bus),
        (current.negative, supply.negative),
        (voltage.negative, supply.negative),
        (output.negative, supply.negative),
        (current.vref, reference.vref),
        (connectors.voltage.top, reference.vref),
        (connectors.voltage.wiper, voltage.knob),
        (connectors.voltage.bottom, output.out_neg),
        (current.setpoint, voltage.setpoint),
        (voltage.drive, output.drive),
        (voltage.out_pos, output.out_pos),
        (connectors.out_pos, output.out_pos),
        (reference.out_neg, output.out_neg),
        (current.out_neg, output.out_neg),
        (voltage.out_neg, output.out_neg),
        (connectors.out_neg, output.out_neg),
    ] {
        board.connect(a, b);
    }
    board.connect_interface(&current.knob, &connectors.current);

    board.label(supply.gnd, NetLabel::global("GND"));
    for (node, name) in [
        (supply.bus, "C_IN+"),
        (output.out_pos, "OUT+"),
        (output.out_neg, "OUT-"),
    ] {
        board.label(node, NetLabel::local(name));
    }
    // Names for the simulations only: these nets have none in the original.
    board.sim_alias(supply.negative, "NEGATIVE");
    board.sim_alias(reference.vref, "VREF");
    (board, connectors)
}
