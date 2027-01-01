//! The connectors. The board takes the place of the muting module of the turntable, so its contacts are
//! those of the wiring there; two contacts here are one of the original 9-pin connectors.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    channel::Pickup,
    parts::{Socket1x06, Socket2x09, ordered},
};

#[derive(Interface)]
pub struct ConnectorPorts<T = Node> {
    pub relay_on: T,
    pub gnd: T,
    pub left_pickup: Pickup<T>,
    pub right_pickup: Pickup<T>,
    pub supply_21v: T,
    pub supply_30v: T,
    pub left_output: T,
    pub right_output: T,
}

#[derive(Debug, Clone)]
pub struct Connectors;

impl SubcircuitGenerator for Connectors {
    type Options = ();
    type Interface = ConnectorPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: ConnectorPorts) {
        let main_board = socket(c, "main_board", "From main PCB");
        connect_pairs(
            c,
            &main_board,
            [
                Some(ports.relay_on),
                Some(ports.gnd),
                // The shields of the pickup cable.
                Some(ports.gnd),
                Some(ports.left_pickup.signal),
                Some(ports.left_pickup.ret),
                Some(ports.right_pickup.signal),
                Some(ports.right_pickup.ret),
                Some(ports.supply_21v),
                Some(ports.supply_30v),
            ],
        );

        // Only the supplies go on to the keyboard. The other contacts are the remote control of the
        // BeoGram 4004, which this board does not have.
        let keyboard = socket(c, "keyboard", "From Keyboard");
        connect_pairs(
            c,
            &keyboard,
            [
                None,
                Some(ports.supply_30v),
                None,
                None,
                None,
                Some(ports.supply_21v),
                Some(ports.gnd),
                None,
                None,
            ],
        );

        let amplifier = Socket1x06::new("From Wire");
        let amplifier = ordered(amplifier, "BOOMELE", "2.54-1*6P", "C40877");
        let amplifier = c.instantiate_part(Named("amplifier", amplifier));
        c.connect(amplifier.p1, ports.left_output);
        c.connect(amplifier.p3, ports.right_output);
        // Signal ground and chassis.
        c.connect(amplifier.p5, ports.gnd);
        c.connect(amplifier.p6, ports.gnd);
        // The remote control again.
        c.no_connect(amplifier.p2);
        c.no_connect(amplifier.p4);

        // The turntable makes the supplies, which ERC cannot see through the passive contacts.
        for supply in [ports.supply_30v, ports.gnd] {
            c.power_flag(supply);
        }
    }
}

/// The contacts of a socket of 2 x 9, in the order of their numbers.
#[track_caller]
fn socket(c: &mut CircuitBuilder, name: &str, value: &str) -> [Node; 18] {
    let part = ordered(
        Socket2x09::new(value),
        "HCTL",
        "PM254-2-09-W-8.5",
        "C2897429",
    );
    let part = c.instantiate_part(Named(name, part));
    std::array::from_fn(|index| part[(index + 1).to_string().as_str()])
}

/// Connects contacts 1 and 2 to the first node, 3 and 4 to the second and so on.
fn connect_pairs(c: &mut CircuitBuilder, contacts: &[Node; 18], nodes: [Option<Node>; 9]) {
    for (pair, node) in contacts.chunks(2).zip(nodes) {
        for &contact in pair {
            match node {
                Some(node) => c.connect(contact, node),
                None => c.no_connect(contact),
            }
        }
    }
}
