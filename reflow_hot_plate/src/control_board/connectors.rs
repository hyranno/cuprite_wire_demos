//! The connectors to the front panel and for extensions, with the pull-ups of their buses.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{AuxHeader, PanelConnector, Resistor0603, between, ordered, test_point},
    signals::{AuxSignals, PanelSignals},
};

#[derive(Interface)]
pub struct PanelPorts<T = Node> {
    pub v3v3: T,
    pub gnd: T,
    pub signals: PanelSignals<T>,
    /// The contacts of the cable, from contact 1. The cable swaps the ends: contact 1 here is contact 10 of
    /// the front panel.
    pub contacts: [T; 10],
}

#[derive(Debug, Clone)]
pub struct Panel;

impl SubcircuitGenerator for Panel {
    type Options = ();
    type Interface = PanelPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: PanelPorts) {
        let PanelPorts {
            v3v3,
            gnd,
            signals,
            contacts,
        } = ports;
        let cable =
            c.instantiate_part(Named("cable", ordered(PanelConnector::new(), "52808-1070")));
        for (index, contact) in contacts.into_iter().enumerate() {
            c.connect(cable[(index + 1).to_string().as_str()], contact);
        }
        c.connect(contacts[0], gnd);
        c.connect(contacts[1], signals.sda);
        c.connect(contacts[2], gnd);
        c.connect(contacts[3], signals.scl);
        // The original has no names for the contacts behind the resistors. With those of the front panel, ERC of
        // the connected boards finds swapped wires.
        for (name, value, signal, contact, label) in [
            ("r_status", "270R", signals.status, contacts[4], "STATUS"),
            ("r_left", "100R", signals.left, contacts[5], "LEFT"),
            ("r_right", "100R", signals.right, contacts[6], "RIGHT"),
            ("r_up", "100R", signals.up, contacts[7], "UP"),
            ("r_down", "100R", signals.down, contacts[8], "DOWN"),
        ] {
            between(c, name, Resistor0603::new(value), signal, contact);
            c.label(contact, NetLabel::local(label));
        }
        c.connect(contacts[9], v3v3);

        between(c, "r_scl", Resistor0603::new("10k"), v3v3, signals.scl);
        between(c, "r_sda", Resistor0603::new("10k"), v3v3, signals.sda);
        test_point(c, "tp_scl", signals.scl);
        test_point(c, "tp_sda", signals.sda);
    }
}

#[derive(Interface)]
pub struct AuxPorts<T = Node> {
    pub v3v3: T,
    pub gnd: T,
    pub signals: AuxSignals<T>,
}

#[derive(Debug, Clone)]
pub struct Aux;

impl SubcircuitGenerator for Aux {
    type Options = ();
    type Interface = AuxPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: AuxPorts) {
        let AuxPorts { v3v3, gnd, signals } = ports;
        let header = c.instantiate_part(Named("header", AuxHeader::new()));
        for (contact, node) in [
            (header.p1, v3v3),
            (header.p2, signals.scl),
            (header.p3, signals.sda),
            (header.p6, signals.cs),
            (header.p7, signals.miso),
            (header.p8, signals.sck),
            (header.p9, signals.mosi),
            (header.p10, gnd),
        ] {
            c.connect(contact, node);
        }
        c.no_connect(header.p4);
        c.no_connect(header.p5);
        between(c, "r_scl", Resistor0603::new("10k"), v3v3, signals.scl);
        between(c, "r_sda", Resistor0603::new("10k"), v3v3, signals.sda);
    }
}
