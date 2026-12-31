//! The current limit (CC): takes over from the voltage loop when the load draws more than what is set.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    connectors::Knob,
    parts::{Bc557, D1n4148, DiscCapacitor, Op07, PanelLed, Resistor, between, diode, op_amp},
};

#[derive(Interface)]
pub struct CurrentLoopPorts<T = Node> {
    pub bus: T,
    pub negative: T,
    pub gnd: T,
    /// The negative output, which the shunt lifts above GND by 0.47 V for each ampere.
    pub out_neg: T,
    pub vref: T,
    /// Sets the limit. Its range is 5 mV to 1.83 V above GND, which is 3.9 A at the most: `vref` is above `out_neg`, so
    /// it rises with the current. The original calculates 1.55 V and 3.3 A.
    pub knob: Knob<T>,
    /// What the voltage loop follows. Pulled down here to limit the current.
    pub setpoint: T,
}

#[derive(Debug, Clone)]
pub struct CurrentLoop;

impl SubcircuitGenerator for CurrentLoop {
    type Options = ();
    type Interface = CurrentLoopPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: CurrentLoopPorts) {
        let r_range = Resistor::new("56k");
        between(c, "r_range", r_range, ports.knob.top, ports.vref);
        let r_minimum = Resistor::new("33");
        between(c, "r_minimum", r_minimum, ports.knob.bottom, ports.gnd);

        let amp = op_amp(c, "amp", Op07::new(), ports.bus, ports.negative);
        c.connect(amp.in_p, ports.knob.wiper);
        between(c, "r_sense", Resistor::new("10k"), amp.in_n, ports.out_neg);
        let c_integrator = DiscCapacitor::new("330pF");
        between(c, "c_integrator", c_integrator, amp.out, amp.in_n);
        // Only pulls down, so the lower of the two loops wins.
        diode(c, "d_gate", D1n4148::new(), ports.setpoint, amp.out);

        self.indicator(c, amp.out, &ports);
    }
}

impl CurrentLoop {
    /// Lights the LED while the output of the op-amp is low, that is while the current is limited.
    fn indicator(&self, c: &mut CircuitBuilder, amp_out: Node, ports: &CurrentLoopPorts) {
        let switch = c.instantiate_part(Named("led_switch", Bc557::new()));
        c.connect(switch.e, ports.bus);
        between(c, "r_led_off", Resistor::new("2.2k"), ports.bus, switch.b);
        between(c, "r_led_on", Resistor::new("10k"), switch.b, amp_out);
        let anode = c.add_node();
        between(c, "r_led", Resistor::new("4.7k"), switch.c, anode);
        diode(c, "led", PanelLed::new(), anode, ports.gnd);
    }
}
