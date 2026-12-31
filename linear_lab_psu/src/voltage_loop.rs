//! The voltage loop (CV): holds the output at the setpoint times the gain of the divider.

use cuprite_wire::{
    circuit::{CircuitBuilder, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{DiscCapacitor, FilmCapacitor, Op07, Resistor, between, op_amp, quarter_watt};

#[derive(Interface)]
pub struct VoltageLoopPorts<T = Node> {
    pub bus: T,
    pub negative: T,
    pub out_pos: T,
    pub out_neg: T,
    /// The wiper of the knob for the voltage, which is between the reference and `out_neg`.
    pub knob: T,
    /// The filtered voltage of the knob, unless the current loop pulls it down.
    pub setpoint: T,
    /// To the pass stage.
    pub drive: T,
}

#[derive(Debug, Clone)]
pub struct VoltageLoop;

impl SubcircuitGenerator for VoltageLoop {
    type Options = ();
    type Interface = VoltageLoopPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: VoltageLoopPorts) {
        let VoltageLoopPorts {
            bus,
            negative,
            out_pos,
            out_neg,
            knob,
            setpoint,
            drive,
        } = ports;
        let filtered = c.add_node();
        between(c, "r_filter", Resistor::new("27k"), knob, filtered);
        between(
            c,
            "c_filter",
            FilmCapacitor::new("100nF"),
            filtered,
            out_neg,
        );
        // Lets the current loop pull the setpoint down without discharging the filter at once.
        let r_gate = quarter_watt("2.2k");
        between(c, "r_gate", r_gate, setpoint, filtered);

        let amp = op_amp(c, "amp", Op07::new(), bus, negative);
        c.connect(amp.in_p, setpoint);
        c.connect(amp.out, drive);
        // Sets the gain, 1 + `r_upper` / 27 kΩ. As in the schematic of the original; its other documents have 56 kΩ (see
        // `differences.md`).
        let r_upper = quarter_watt("2.2k");
        between(c, "r_upper", r_upper, amp.in_n, out_pos);
        between(c, "r_lower", Resistor::new("27k"), amp.in_n, out_neg);
        let c_lead = DiscCapacitor::new("100pF");
        between(c, "c_lead", c_lead, amp.in_n, out_pos);
        let c_integrator = DiscCapacitor::new("100pF");
        between(c, "c_integrator", c_integrator, drive, amp.in_n);
    }
}
