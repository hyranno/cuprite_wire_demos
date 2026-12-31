//! One channel of the preamplifier. The board has two, left and right.
//!
//! The RIAA curve has the time constants 3180 µs, 318 µs and 75 µs. The first stage makes the first two in its
//! feedback, and the network between the stages the third.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    spice::variation::Tolerance,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Electrolytic6mm, NetTie, Opa2134, Opa2134Nodes, between, c_10u, c_10u_electrolytic, c_22u,
    c_100n, film, ordered, r_100k, resi, uni_royal, yageo_rc, yageo_rt,
};

/// The two wires of a channel of the pickup.
#[derive(Interface)]
pub struct Pickup<T = Node> {
    pub signal: T,
    /// Joins GND at the first stage only, so that no other current flows in it.
    pub ret: T,
}

#[derive(Interface)]
pub struct ChannelPorts<T = Node> {
    pub supply: T,
    pub gnd: T,
    pub pickup: Pickup<T>,
    pub output: T,
}

#[derive(Debug, Clone)]
pub struct Channel;

impl SubcircuitGenerator for Channel {
    type Options = ();
    type Interface = ChannelPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: ChannelPorts) {
        let amp = ordered(
            Opa2134::new(),
            "Texas Instruments",
            "OPA2134UA/2K5",
            "C87361",
        );
        let amp = c.instantiate_part(Named("amp", amp));
        c.connect(amp.v_pos, ports.supply);
        c.connect(amp.v_neg, ports.gnd);
        between(c, "c_supply", c_100n(), ports.gnd, ports.supply);
        c.sim_alias(amp.unit1.out, "FIRST_OUT");
        c.sim_alias(amp.unit2.out, "SECOND_OUT");

        self.input(c, &amp, &ports);
        self.first_stage(c, &amp, ports.gnd);
        self.network_75us(c, &amp, ports.gnd);
        self.second_stage(c, &amp, &ports);
    }
}

impl Channel {
    /// The load of the pickup, 47 kΩ and 100 pF, and the bias at half of the supply.
    fn input(&self, c: &mut CircuitBuilder, amp: &Opa2134Nodes, ports: &ChannelPorts) {
        let gnd = ports.gnd;
        between(c, "star_point", NetTie::new(), ports.pickup.ret, gnd);
        let c_load = film("100pF", "FKP2D001001D00JSSD");
        between(c, "c_load", c_load, gnd, ports.pickup.signal);
        let c_input = c_10u_electrolytic();
        between(c, "c_input", c_input, amp.unit1.in_p, ports.pickup.signal);

        // The filter keeps the ripple of the supply out of the first stage, which would amplify it.
        let reference = c.add_node();
        between(c, "r_reference_upper", r_100k(), ports.supply, reference);
        between(c, "r_reference_lower", r_100k(), reference, gnd);
        between(c, "c_reference", c_22u(), reference, gnd);
        let r_bias = resi("47k", "PTFR1206B47K0P9", "C351465");
        between(c, "r_bias", r_bias, reference, amp.unit1.in_p);
    }

    /// 25 dB at 1 kHz, with the pole of 3180 µs and the zero of 318 µs.
    fn first_stage(&self, c: &mut CircuitBuilder, amp: &Opa2134Nodes, gnd: Node) {
        let stage = &amp.unit1;
        let [pole, ground_side] = [c.add_node(), c.add_node()];
        let r_pole = yageo_rc("95.3k", "RC1206FR-0795K3L", "C274048");
        between(c, "r_pole", r_pole, pole, stage.in_n);
        let c_pole = film("33nF", "MKS2C023301A00JSSD");
        between(c, "c_pole", c_pole, stage.in_n, pole);
        let r_zero = yageo_rt("10k", "RT1206BRD0710KL", "C136889");
        between(c, "r_zero", r_zero, stage.out, pole);

        let r_gain1 = yageo_rt("590", "RT1206BRD07590RL", "C870807");
        between(c, "r_gain1", r_gain1, stage.in_n, ground_side);
        // Leaves the DC gain at 1.
        let c_gain1 = ordered(
            Electrolytic6mm::new("220uF"),
            "KNSCHA",
            "189RV0019",
            "C7471881",
        )
        .with_tolerance(Tolerance::percent(20.0));
        between(c, "c_gain1", c_gain1, ground_side, gnd);
    }

    /// The pole of 75 µs. It passes DC too, which biases the second stage.
    fn network_75us(&self, c: &mut CircuitBuilder, amp: &Opa2134Nodes, gnd: Node) {
        let node = amp.unit2.in_p;
        let r_series = yageo_rt("2.37k", "RT1206BRD072K37L", "C870623");
        between(c, "r_series", r_series, node, amp.unit1.out);
        let r_shunt = yageo_rc("54.9k", "RC1206FR-0754K9L", "C488896");
        between(c, "r_shunt", r_shunt, node, gnd);
        let c_shunt = film("33nF", "MKS2C023301A00JSSD");
        between(c, "c_shunt", c_shunt, gnd, node);
    }

    /// A gain of 4.75 (13.5 dB) at all audio frequencies, and the output.
    fn second_stage(&self, c: &mut CircuitBuilder, amp: &Opa2134Nodes, ports: &ChannelPorts) {
        let stage = &amp.unit2;
        let [ground_side, behind_resistor] = [c.add_node(), c.add_node()];
        let r_feedback = resi("7.5k", "PTFR1206B7K50P9", "C351451");
        between(c, "r_feedback", r_feedback, stage.out, stage.in_n);
        let r_gain2 = yageo_rt("2k", "RT1206BRD072KL", "C706409");
        between(c, "r_gain2", r_gain2, stage.in_n, ground_side);
        between(c, "c_gain2", c_10u_electrolytic(), ground_side, ports.gnd);

        // Between the op-amp and the capacitance of the cable, and the short circuit of the mute relay.
        let r_output = uni_royal("100", "1206W4F1000T5E", "C17901");
        between(c, "r_output", r_output, behind_resistor, stage.out);
        between(c, "c_output", c_10u(), behind_resistor, ports.output);
    }
}
