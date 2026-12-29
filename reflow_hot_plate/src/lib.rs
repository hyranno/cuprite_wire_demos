//! The reflow hot plate of Ignacy Kajdan, rewritten with cuprite_wire. An unofficial rewrite: see `NOTICE`.
//!
//! It has three boards. The front panel and the heatbed are here; the control board is not written yet.

pub mod front_panel;
pub mod heatbed;
pub mod parts;

use cuprite_wire::{
    circuit::{BuiltCircuit, CircuitBuilder, References},
    subcircuit::{Interface, SubcircuitGenerator},
};

use front_panel::FrontPanel;
use heatbed::Heatbed;

/// Each board alone, by the name of its directory in `boards/`.
pub fn boards() -> [(&'static str, BuiltCircuit); 2] {
    [("front_panel", front_panel()), ("heatbed", heatbed())]
}

/// The front panel alone, with the references of the original.
pub fn front_panel() -> BuiltCircuit {
    alone(&FrontPanel, include_str!("../boards/front_panel/refs.toml"))
}

/// The heatbed alone, with the references of the original.
pub fn heatbed() -> BuiltCircuit {
    alone(&Heatbed, include_str!("../boards/heatbed/refs.toml"))
}

fn alone(board: &impl SubcircuitGenerator<Options = ()>, refs: &str) -> BuiltCircuit {
    let mut circuit = CircuitBuilder::new();
    let interface = Interface::from_fn(|_| circuit.add_node());
    board.construct_subcircuit(&(), &mut circuit, interface);
    circuit.build(&()).with_references(references(refs))
}

/// The table `[refs]` of a `refs.toml`, which the comparison with the original reads too.
fn references(config: &str) -> References {
    let config: toml::Table = config.parse().expect("valid TOML");
    let refs = config["refs"].as_table().expect("[refs] is a table");
    refs.iter()
        .map(|(path, reference)| (path, reference.as_str().expect("a reference is a string")))
        .collect()
}
