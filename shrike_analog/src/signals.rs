//! Signals that belong together.

use cuprite_wire::{circuit::Node, subcircuit::Interface};

/// Between the FPGA and the analog half of an ADC: the two wires of its feedback loop.
#[derive(Interface)]
pub struct AdcLoop<T = Node> {
    /// High while the integrator is below the reference.
    pub comparator: T,
    /// What the FPGA answers, 60 ns later.
    pub feedback: T,
}
