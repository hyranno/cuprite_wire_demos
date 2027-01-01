//! The relays and the terminals for the wires to measure (the sheets `relay_block` and `relay_block_sense`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{OptionalShunt, Resistor330, Terminal1x02, Terminal1x10, Tlp3558a, between},
    signals::Pair,
};

#[derive(Interface)]
pub struct SwitchPorts<T = Node> {
    /// High closes both relays.
    pub control: T,
    pub gnd: T,
    pub a: Pair<T>,
    pub b: Pair<T>,
}

/// Connects a pair of wires to another one: two relays on one output of the FPGA.
#[derive(Debug, Clone)]
pub struct Switch;

impl SubcircuitGenerator for Switch {
    type Options = ();
    type Interface = SwitchPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: SwitchPorts) {
        let SwitchPorts { control, gnd, a, b } = ports;
        for (name, a, b) in [("hi", a.hi, b.hi), ("lo", a.lo, b.lo)] {
            let relay = c.instantiate_part(Named(name, Tlp3558a::new()));
            let resistor = format!("r_{name}");
            between(c, &resistor, Resistor330::new(), relay.anode, control);
            c.connect(relay.cathode, gnd);
            c.connect(relay.drain1, a);
            c.connect(relay.drain2, b);
        }
    }
}

/// The side of the board that the terminals of a [`Bank`] are on. It tells the order of their contacts, and which drain of the
/// relays is at the terminals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The channels 1 to 10.
    Input,
    /// The channels 11 to 20: everything is mirrored.
    Sense,
}

impl Side {
    /// The contacts for HI and LO of the channel `index`, from 0, on a terminal block for five channels.
    fn contacts(self, index: usize) -> Pair<String> {
        let (hi, lo) = match self {
            Side::Input => (9 - 2 * index, 10 - 2 * index),
            Side::Sense => (2 + 2 * index, 1 + 2 * index),
        };
        Pair {
            hi: hi.to_string(),
            lo: lo.to_string(),
        }
    }
}

#[derive(Interface)]
pub struct BankPorts<T = Node> {
    pub controls: [T; 10],
    pub gnd: T,
    /// At the terminals.
    pub inputs: [Pair<T>; 10],
    /// Where all channels of the bank meet.
    pub bus: Pair<T>,
}

/// Ten channels with their terminals.
#[derive(Debug, Clone)]
pub struct Bank {
    pub side: Side,
}

impl SubcircuitGenerator for Bank {
    type Options = ();
    type Interface = BankPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: BankPorts) {
        let blocks = ["terminals1", "terminals2"]
            .map(|name| c.instantiate_part(Named(name, Terminal1x10::new())));
        for (i, (input, control)) in ports.inputs.iter().zip(ports.controls).enumerate() {
            let switch = c.instantiate_subcircuit(Named(&format!("channel{}", i + 1), Switch));
            c.connect(switch.control, control);
            c.connect(switch.gnd, ports.gnd);
            let (outside, inside) = match self.side {
                Side::Input => (&switch.a, &switch.b),
                Side::Sense => (&switch.b, &switch.a),
            };
            c.connect_interface(outside, input);
            c.connect_interface(inside, &ports.bus);

            let contacts = self.side.contacts(i % 5);
            c.connect(blocks[i / 5][&contacts.hi], input.hi);
            c.connect(blocks[i / 5][&contacts.lo], input.lo);
        }
        let first = &ports.inputs[0];
        between(c, "shunt", OptionalShunt::new(), first.hi, first.lo);
    }
}

#[derive(Interface)]
pub struct BusPorts<T = Node> {
    pub bus2_input: T,
    pub bus2_sense: T,
    pub gnd: T,
    /// The bus of the channels 1 to 10, and the terminals `Input`.
    pub input: Pair<T>,
    /// The bus of the channels 11 to 20.
    pub bus2: Pair<T>,
    /// The terminals `Sense`.
    pub sense: Pair<T>,
}

/// The terminals for the wires to the multimeter, and the relays that connect the second bus to one of them.
#[derive(Debug, Clone)]
pub struct Buses;

impl SubcircuitGenerator for Buses {
    type Options = ();
    type Interface = BusPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: BusPorts) {
        for (name, control, a, b) in [
            ("to_input", ports.bus2_input, &ports.input, &ports.bus2),
            ("to_sense", ports.bus2_sense, &ports.bus2, &ports.sense),
        ] {
            let switch = c.instantiate_subcircuit(Named(name, Switch));
            c.connect(switch.control, control);
            c.connect(switch.gnd, ports.gnd);
            c.connect_interface(&switch.a, a);
            c.connect_interface(&switch.b, b);
        }
        let Pair { hi, lo } = ports.input;
        between(c, "input_terminals", Terminal1x02::new(), hi, lo);
        // Mirrored, as the channels 11 to 20 are.
        let Pair { hi, lo } = ports.sense;
        between(c, "sense_terminals", Terminal1x02::new(), lo, hi);
    }
}
