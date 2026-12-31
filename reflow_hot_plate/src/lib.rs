//! The reflow hot plate of Ignacy Kajdan, rewritten with cuprite_wire. An unofficial rewrite: see `NOTICE`.
//!
//! It has three boards. [`boards`] gives each alone, as it is made, and [`hot_plate`] all of them connected.

pub mod control_board;
pub mod front_panel;
pub mod heatbed;
pub mod parts;
pub mod signals;

use cuprite_wire::{
    circuit::{BuiltCircuit, CircuitBuilder, Named, References},
    subcircuit::{Interface, SubcircuitGenerator},
};

use control_board::ControlBoard;
use front_panel::FrontPanel;
use heatbed::{Heatbed, Trace};
use parts::Heater;

const CONTROL_BOARD_REFS: &str = include_str!("../boards/control_board/refs.toml");
const FRONT_PANEL_REFS: &str = include_str!("../boards/front_panel/refs.toml");
const HEATBED_REFS: &str = include_str!("../boards/heatbed/refs.toml");

/// Each board alone, by the name of its directory in `boards/`.
pub fn boards() -> [(&'static str, BuiltCircuit); 3] {
    [
        ("control_board", control_board()),
        ("front_panel", front_panel()),
        ("heatbed", heatbed()),
    ]
}

/// The control board alone, with the references of the original.
pub fn control_board() -> BuiltCircuit {
    alone(&ControlBoard, CONTROL_BOARD_REFS)
}

/// The front panel alone, with the references of the original.
pub fn front_panel() -> BuiltCircuit {
    alone(&FrontPanel, FRONT_PANEL_REFS)
}

/// The heatbed alone, with the references of the original.
pub fn heatbed() -> BuiltCircuit {
    let heatbed = Heatbed { trace: Trace::Wire };
    alone(&heatbed, HEATBED_REFS)
}

/// The contacts of the flat cable: those of the control board, and those of the front panel. It swaps the ends.
pub fn panel_cable() -> impl Iterator<Item = (usize, usize)> {
    (1..=10).map(|contact| (contact, 11 - contact))
}

/// The three boards with the wires between them, and the heater as a part between the pads of the heatbed.
///
/// `cable` is [`panel_cable`], or another one to see what ERC says about it.
pub fn hot_plate(cable: impl IntoIterator<Item = (usize, usize)>) -> BuiltCircuit {
    let mut c = CircuitBuilder::new();
    let control = c.instantiate_board(Named("control_board", ControlBoard));
    let panel = c.instantiate_board(Named("front_panel", FrontPanel));
    let heatbed = Heatbed {
        trace: Trace::Outside,
    };
    let heatbed = c.instantiate_board(Named("heatbed", heatbed));

    // The I²C bus of the display has other names on the two boards of the original.
    let [_, sda, _, scl, ..] = control.panel;
    c.allow_board_names(scl, ["LCD_SCL", "SCL"]);
    c.allow_board_names(sda, ["LCD_SDA", "SDA"]);
    c.connect_pin_map(control.panel, panel, cable);
    c.connect_pins(control.heater, heatbed);
    let heater = c.instantiate_part(Named("heater", Heater::new("2.74")));
    c.connect_pins([heater.p1, heater.p2], heatbed);

    let references = References::new()
        .with_board("control_board", references(CONTROL_BOARD_REFS))
        .with_board("front_panel", references(FRONT_PANEL_REFS))
        .with_board("heatbed", references(HEATBED_REFS));
    c.build(&()).with_references(references)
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
