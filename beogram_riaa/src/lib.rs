//! The BeoGram 4002 RIAA preamplifier of Christian Leicht, rewritten with cuprite_wire. An unofficial
//! rewrite: see `NOTICE`.

pub mod channel;
pub mod connectors;
pub mod mute;
pub mod parts;
pub mod supply;

use cuprite_wire::{
    circuit::{BuiltCircuit, CircuitBuilder, Named, References},
    naming::NetLabel,
};

use channel::Channel;
use connectors::Connectors;
use mute::Mute;
use supply::Supply;

/// The whole board, with the references of the original.
pub fn board() -> BuiltCircuit {
    circuit().build(&()).with_references(references())
}

/// The table `[refs]` of `refs.toml`, which the comparison with the original reads too.
fn references() -> References {
    let config: toml::Table = include_str!("../refs.toml").parse().expect("valid TOML");
    let refs = config["refs"].as_table().expect("[refs] is a table");
    refs.iter()
        .map(|(path, reference)| (path, reference.as_str().expect("a reference is a string")))
        .collect()
}

fn circuit() -> CircuitBuilder {
    let mut board = CircuitBuilder::new();
    let connectors = board.instantiate_subcircuit(Named("connectors", Connectors));
    let supply = board.instantiate_subcircuit(Named("supply", Supply));
    let left = board.instantiate_subcircuit(Named("left", Channel));
    let right = board.instantiate_subcircuit(Named("right", Channel));
    let mute = board.instantiate_subcircuit(Named("mute", Mute::default()));
    let gnd = connectors.gnd;
    for (a, b) in [
        (supply.unregulated, connectors.supply_30v),
        (supply.gnd, gnd),
        (left.supply, supply.regulated),
        (left.gnd, gnd),
        (left.output, connectors.left_output),
        (right.supply, supply.regulated),
        (right.gnd, gnd),
        (right.output, connectors.right_output),
        (mute.supply, connectors.supply_21v),
        (mute.gnd, gnd),
        (mute.relay_on, connectors.relay_on),
        (mute.left, connectors.left_output),
        (mute.right, connectors.right_output),
    ] {
        board.connect(a, b);
    }
    board.connect_interface(&left.pickup, &connectors.left_pickup);
    board.connect_interface(&right.pickup, &connectors.right_pickup);

    for (node, name) in [
        (gnd, "GND"),
        (connectors.supply_30v, "30V"),
        (connectors.supply_21v, "21V"),
        (supply.regulated, "24VDC+"),
    ] {
        board.label(node, NetLabel::global(name));
    }
    for (node, name) in [
        (connectors.relay_on, "RELAY_ON"),
        (left.pickup.signal, "L_IN_PICKUP"),
        (left.pickup.ret, "GND_L_IN_PICKUP"),
        (left.output, "L_OUT"),
        (right.pickup.signal, "R_IN_PICKUP"),
        (right.pickup.ret, "GND_R_IN_PICKUP"),
        (right.output, "R_OUT"),
    ] {
        board.label(node, NetLabel::local(name));
    }
    board
}
