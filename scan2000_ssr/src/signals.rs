//! Signals that belong together.

use cuprite_wire::{circuit::Node, subcircuit::Interface};

/// The two wires of a measurement.
#[derive(Interface)]
pub struct Pair<T = Node> {
    pub hi: T,
    pub lo: T,
}

/// What the multimeter sends: a shift register with a latch, as on the card of the manufacturer.
#[derive(Interface)]
pub struct Commands<T = Node> {
    pub clk: T,
    pub data: T,
    pub strobe: T,
}

/// The outputs of the FPGA. High closes the relays.
#[derive(Interface)]
pub struct Controls<T = Node> {
    /// Channels 1 to 20.
    pub channels: [T; 20],
    /// Connects the channels 11 to 20 to the terminals `Input`, where the channels 1 to 10 always are.
    pub bus2_input: T,
    /// Connects the channels 11 to 20 to the terminals `Sense`, for measurements with four wires.
    pub bus2_sense: T,
}

/// The pins with which the FPGA loads its configuration, named as the FPGA sees them.
#[derive(Interface)]
pub struct Configuration<T = Node> {
    pub sck: T,
    pub sdi: T,
    pub sdo: T,
    pub cs_n: T,
    /// Low holds the FPGA in reset.
    pub creset_n: T,
    /// High when the configuration is loaded.
    pub cdone: T,
}
