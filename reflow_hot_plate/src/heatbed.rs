//! The heatbed: an aluminium board of 80 mm x 80 mm whose trace is the heater.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    subcircuit::SubcircuitGenerator,
};

use crate::parts::{MountingHole, ScrewPad};

/// Its interface is the two pads for the wires.
///
/// The heater is no part: it is the trace between the pads, 2.5 m long and 0.449 mm wide. So the two pads are
/// one net here, as in the original. By the notes in the original, the trace has 2.74 Ω when it is cold and
/// 4.81 Ω when it is 200 °C warmer, for 5 A from 24 V.
#[derive(Debug, Clone)]
pub struct Heatbed;

impl SubcircuitGenerator for Heatbed {
    type Options = ();
    type Interface = [Node; 2];

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, wires: [Node; 2]) {
        for (name, wire) in ["terminal1", "terminal2"].into_iter().zip(wires) {
            let terminal = ScrewPad::new().exclude_from_bom();
            let terminal = c.instantiate_part(Named(name, terminal));
            c.connect(terminal.p1, wire);
        }
        let [start, end] = wires;
        c.connect(start, end);

        for name in ["hole1", "hole2", "hole3", "hole4"] {
            c.instantiate_part(Named(name, MountingHole::new()));
        }
    }
}
