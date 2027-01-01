//! The connector to the multimeter, and the buffers for its signals (the first sheet).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        Capacitor100n, Electrolytic10u, Lvc125, Resistor10k, Resistor330, SlotConnector,
        SolderJumper3, between, test_point,
    },
    signals::Commands,
};

#[derive(Interface)]
pub struct SlotPorts<T = Node> {
    /// From the multimeter.
    pub v5: T,
    pub gnd: T,
    pub commands: Commands<T>,
    /// Tells the multimeter which card this is. The jumper connects it to +5 V for 10 channels, to `data` for 20.
    pub id: T,
    /// From the multimeter. Low holds the FPGA in reset.
    pub reset_n: T,
}

/// The connector with the jumper for the type of the card.
#[derive(Debug, Clone)]
pub struct Slot;

impl SubcircuitGenerator for Slot {
    type Options = ();
    type Interface = SlotPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: SlotPorts) {
        let SlotPorts { v5, gnd, .. } = ports;
        let Commands { clk, data, strobe } = ports.commands;
        let connector = c.instantiate_part(Named("connector", SlotConnector::new()));
        // Both rows have the same signals, but for contact 4.
        for (contacts, node) in [
            (&[1, 2, 3, 10, 12, 14, 16][..], gnd),
            (&[5, 6, 7, 8], v5),
            (&[9], ports.reset_n),
            (&[11], strobe),
            (&[13], clk),
            (&[15], data),
        ] {
            for contact in contacts {
                c.connect(connector[&format!("a{contact}")], node);
                c.connect(connector[&format!("b{contact}")], node);
            }
        }
        c.connect(connector["a4"], gnd);
        c.connect(connector["b4"], ports.id);
        // ERC does not see that the multimeter supplies the card.
        c.power_flag(v5);
        c.power_flag(gnd);

        let card = SolderJumper3::new().exclude_from_bom();
        let card = c.instantiate_part(Named("card_jumper", card));
        c.connect(card.common, ports.id);
        c.connect(card.a, v5);
        c.connect(card.b, data);

        between(c, "c_supply", Electrolytic10u::new(), v5, gnd);
        for (name, number, node) in [
            ("tp_data", "5286", data),
            ("tp_clk", "5286", clk),
            ("tp_strobe", "5286", strobe),
            ("tp_gnd", "5281", gnd),
        ] {
            test_point(c, name, number, node);
        }
    }
}

#[derive(Interface)]
pub struct BufferPorts<T = Node> {
    pub v5: T,
    pub v3v3: T,
    pub gnd: T,
    /// From the multimeter.
    pub commands: Commands<T>,
    pub reset_n: T,
    /// To the FPGA, with 3.3 V.
    pub buffered: Commands<T>,
    pub creset_n: T,
}

/// Makes 3.3 V of the signals of the multimeter.
#[derive(Debug, Clone)]
pub struct Buffers;

impl SubcircuitGenerator for Buffers {
    type Options = ();
    type Interface = BufferPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: BufferPorts) {
        let BufferPorts { v3v3, gnd, .. } = ports;
        let buffer = c.instantiate_part(Named("buffer", Lvc125::new()));
        c.connect(buffer.vcc, v3v3);
        c.connect(buffer.gnd, gnd);
        between(c, "c_buffer", Capacitor100n::new(), v3v3, gnd);

        let reset_out = c.add_node();
        for (gate, name, input, output) in [
            (1, "strobe", ports.commands.strobe, ports.buffered.strobe),
            (2, "reset", ports.reset_n, reset_out),
            (3, "data", ports.commands.data, ports.buffered.data),
            (4, "clk", ports.commands.clk, ports.buffered.clk),
        ] {
            let gate = buffer.unit(gate);
            c.connect(gate["disable"], gnd);
            c.connect(gate["output"], output);
            let resistor = format!("r_{name}");
            between(c, &resistor, Resistor330::new(), gate["input"], input);
        }
        // Without a multimeter: no commands, and no reset.
        let Commands { clk, data, strobe } = ports.commands;
        for (name, node) in [("strobe", strobe), ("data", data), ("clk", clk)] {
            let resistor = format!("r_{name}_low");
            between(c, &resistor, Resistor10k::new(), node, gnd);
        }
        between(
            c,
            "r_reset_high",
            Resistor10k::new(),
            ports.v5,
            ports.reset_n,
        );
        // So that a programmer can pull the reset low.
        between(c, "r_creset", Resistor10k::new(), reset_out, ports.creset_n);
    }
}
