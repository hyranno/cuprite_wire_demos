//! The SCAN2000 of Patrick Baus, a scanner card for multimeters with 20 channels of solid-state relays and an FPGA,
//! rewritten with cuprite_wire. An unofficial rewrite: see `NOTICE`.

pub mod fpga;
pub mod parts;
pub mod relays;
pub mod signals;
pub mod slot;
pub mod supply;

use cuprite_wire::{
    circuit::{BuiltCircuit, CircuitBuilder, Named, References},
    naming::NetLabel,
    parts::PartExt,
};

use fpga::{Fpga, Memory};
use parts::{Fiducial, OpenHardwareLogo};
use relays::{Bank, BankPorts, Buses, Side};
use signals::{Commands, Pair};
use slot::{Buffers, Slot, SlotPorts};
use supply::Supply;

/// The nets that leave the board: the simulations add there what is outside of it.
pub struct BoardPorts {
    pub slot: SlotPorts,
    /// The channels 1 to 20.
    pub channels: [Pair; 20],
    /// To the terminals `Input` of the multimeter.
    pub input: Pair,
    /// To the terminals `Sense` of the multimeter.
    pub sense: Pair,
}

/// The whole board, with the references of the original.
pub fn board() -> BuiltCircuit {
    let (circuit, _) = circuit();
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

/// The board without references, and the nets that leave it.
pub fn circuit() -> (CircuitBuilder, BoardPorts) {
    let mut c = CircuitBuilder::new();
    let slot = c.instantiate_subcircuit(Named("slot", Slot));
    let buffers = c.instantiate_subcircuit(Named("buffers", Buffers));
    let supply = c.instantiate_subcircuit(Named("supply", Supply));
    let fpga = c.instantiate_subcircuit(Named("fpga", Fpga));
    let memory = c.instantiate_subcircuit(Named("memory", Memory));
    let bank = |side| Bank { side };
    let bank1 = c.instantiate_subcircuit(Named("bank1", bank(Side::Input)));
    let bank2 = c.instantiate_subcircuit(Named("bank2", bank(Side::Sense)));
    let buses = c.instantiate_subcircuit(Named("buses", Buses));

    let gnd = slot.gnd;
    for node in [
        buffers.gnd,
        supply.gnd,
        fpga.gnd,
        memory.gnd,
        bank1.gnd,
        bank2.gnd,
        buses.gnd,
    ] {
        c.connect(node, gnd);
    }
    c.connect(supply.v5, slot.v5);
    c.connect(buffers.v5, slot.v5);
    for node in [buffers.v3v3, fpga.v3v3, memory.v3v3] {
        c.connect(node, supply.v3v3);
    }
    c.connect(fpga.v1v2, supply.v1v2);

    c.connect_interface(&buffers.commands, &slot.commands);
    c.connect(buffers.reset_n, slot.reset_n);
    c.connect_interface(&fpga.commands, &buffers.buffered);
    c.connect(fpga.configuration.creset_n, buffers.creset_n);
    c.connect_interface(&fpga.configuration, &memory.configuration);

    let controls = &fpga.controls;
    c.connect_pins(&controls.channels[..10], bank1.controls);
    c.connect_pins(&controls.channels[10..], bank2.controls);
    c.connect(controls.bus2_input, buses.bus2_input);
    c.connect(controls.bus2_sense, buses.bus2_sense);
    c.connect_interface(&bank1.bus, &buses.input);
    c.connect_interface(&bank2.bus, &buses.bus2);

    // The symbols of KiCad 10 are marked as not in the bill of materials, and the logo also as not on the board. The
    // original has the fiducials in the bill of materials, and the logo on the board.
    for name in ["fiducial1", "fiducial2", "fiducial3"] {
        c.instantiate_part(Named(name, Fiducial::new().with_in_bom(true)));
    }
    let logo = OpenHardwareLogo::new().with_on_board(true);
    c.instantiate_part(Named("logo", logo));

    for (node, name) in [
        (gnd, "GND"),
        (slot.v5, "+5V"),
        (supply.v3v3, "+3V3"),
        (supply.v1v2, "+1V2"),
    ] {
        c.label(node, NetLabel::global(name));
    }
    let configuration = &fpga.configuration;
    let Commands { clk, data, strobe } = slot.commands;
    for (node, name) in [
        (clk, "CLK"),
        (data, "DATA"),
        (strobe, "STROBE"),
        (slot.reset_n, "~{NRST}"),
        (slot.id, "ID"),
        (fpga.commands.clk, "FPGA_CLK"),
        (fpga.commands.data, "FPGA_DATA"),
        (fpga.commands.strobe, "FPGA_STROBE"),
        (configuration.sck, "SCK"),
        (configuration.sdi, "SDI"),
        (configuration.sdo, "SDO"),
        (configuration.cs_n, "~{CS}"),
        (configuration.creset_n, "~{CRESET}"),
        (configuration.cdone, "CDONE"),
        (controls.bus2_input, "Bus2_input_enable"),
        (controls.bus2_sense, "Bus2_sense_enable"),
        (buses.input.hi, "OUT.HI"),
        (buses.input.lo, "OUT.LO"),
        (buses.bus2.hi, "BUS.HI"),
        (buses.bus2.lo, "BUS.LO"),
        (buses.sense.hi, "Sense_HIGH"),
        (buses.sense.lo, "Sense_LOW"),
    ] {
        c.label(node, NetLabel::local(name));
    }

    let BankPorts { inputs: first, .. } = bank1;
    let BankPorts { inputs: second, .. } = bank2;
    let mut channels = first.into_iter().chain(second);
    let channels: [Pair; 20] = std::array::from_fn(|_| channels.next().expect("20 channels"));
    for (number, (control, input)) in (1..).zip(controls.channels.iter().zip(&channels)) {
        c.label(*control, NetLabel::local(format!("CH{number}")));
        c.label(input.hi, NetLabel::local(format!("IN.HI{number}")));
        c.label(input.lo, NetLabel::local(format!("IN.LO{number}")));
    }
    let ports = BoardPorts {
        slot,
        channels,
        input: buses.input,
        sense: buses.sense,
    };
    (c, ports)
}
