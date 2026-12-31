//! The reference voltage, 10.2 V above the negative output.

use cuprite_wire::{
    circuit::{CircuitBuilder, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{Op07, Resistor, between, diode, op_amp, zener};

#[derive(Interface)]
pub struct ReferencePorts<T = Node> {
    pub bus: T,
    /// The negative output. The voltage loop measures from here, so the reference does too.
    pub out_neg: T,
    /// 5.1 V · (1 + `r_upper` / `r_lower`).
    pub vref: T,
}

#[derive(Debug, Clone)]
pub struct Reference;

impl SubcircuitGenerator for Reference {
    type Options = ();
    type Interface = ReferencePorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: ReferencePorts) {
        let ReferencePorts { bus, out_neg, vref } = ports;
        let amp = op_amp(c, "amp", Op07::new(), bus, out_neg);
        c.connect(amp.out, vref);
        // The Zener diode gets its 1 mA from the reference itself, not from the bus with its ripple.
        diode(c, "d_zener", zener(), amp.in_n, vref);
        between(c, "r_zener", Resistor::new("4.7k"), amp.in_n, out_neg);
        between(c, "r_upper", Resistor::new("10k"), amp.in_p, vref);
        between(c, "r_lower", Resistor::new("10k"), amp.in_p, out_neg);
    }
}
