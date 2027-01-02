//! The analog half of a DAC: a filter for the pulses of the FPGA, and a buffer.

use cuprite_wire::{
    circuit::{CircuitBuilder, Node, SharedPart},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{TestPad, between, c0g_capacitor, resistor, test_point};

#[derive(Interface)]
pub struct DacPorts<T = Node> {
    pub gnd: T,
    /// From the FPGA.
    pub pulses: T,
    /// The mean of the pulses, 0 V to 3.3 V.
    pub output: T,
}

#[derive(Debug, Clone)]
pub struct DacChannel {
    /// The number in the text of the test point.
    pub channel: usize,
    /// The MCP6004, and which of its units is the buffer here.
    pub amplifiers: SharedPart,
    pub buffer_unit: u32,
}

impl SubcircuitGenerator for DacChannel {
    type Options = ();
    type Interface = DacPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: DacPorts) {
        let DacPorts {
            gnd,
            pulses,
            output,
        } = ports;
        let buffer = c.place_unit(&self.amplifiers, self.buffer_unit);
        // 100 µs, or 1.6 kHz.
        between(c, "r_filter", resistor("10k"), pulses, buffer["in_p"]);
        between(c, "c_filter", c0g_capacitor("10nF"), buffer["in_p"], gnd);
        c.sim_alias(buffer["in_p"], "FILTERED");
        c.connect(buffer["in_n"], buffer["out"]);
        // Keeps the buffer stable with a cable, and limits the current of a short.
        between(c, "r_out", resistor("100"), buffer["out"], output);
        let pad = TestPad::new(format!("DAC{}_OUT", self.channel));
        test_point(c, "tp_output", pad, output);
    }
}
