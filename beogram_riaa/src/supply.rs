//! The regulator: about 20.8 V for the op-amps from the unregulated 30 V of the turntable.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    spice::variation::Tolerance,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Lm317, between, c_10u, c_100n, d_1n4004, diode, diode_between, ordered, uni_royal, yageo_rt,
};

#[derive(Interface)]
pub struct SupplyPorts<T = Node> {
    /// 30 V with ripple, from the rectifier of the turntable.
    pub unregulated: T,
    pub gnd: T,
    /// For the op-amps. Its net is named `24VDC+`, but it has 1.25 V · (1 + 4.7 kΩ / 300 Ω) = 20.8 V.
    pub regulated: T,
}

#[derive(Debug, Clone)]
pub struct Supply;

impl SubcircuitGenerator for Supply {
    type Options = ();
    type Interface = SupplyPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: SupplyPorts) {
        let SupplyPorts {
            unregulated,
            gnd,
            regulated,
        } = ports;
        let regulator = ordered(Lm317::new(), "onsemi", "LM317D2TR4G", "C12848")
            .with_param_tolerance("vref", Tolerance::absolute(-0.05, 0.05))
            // The datasheet has no minimum.
            .with_param_tolerance("iadj", Tolerance::absolute(-50e-6, 50e-6));
        let regulator = c.instantiate_part(Named("regulator", regulator));
        let adjust = regulator.adj;
        c.connect(regulator.input, unregulated);
        c.connect(regulator.out, regulated);
        let r_upper = yageo_rt("300", "RT1206BRD07300RL", "C870638");
        between(c, "r_upper", r_upper, regulated, adjust);
        let r_lower = uni_royal("4k7", "1206W4F4701T5E", "C17936");
        between(c, "r_lower", r_lower, adjust, gnd);

        between(c, "c_in", c_100n(), unregulated, gnd);
        between(c, "c_out", c_10u(), regulated, gnd);
        // Keeps the ripple out of the feedback.
        between(c, "c_adjust", c_10u(), adjust, gnd);

        // The output must not stay above the input when the turntable is switched off, nor `c_adjust`
        // above the output.
        diode_between(c, "d_reverse", d_1n4004(), regulated, unregulated);
        let d_adjust = diode("1N4002", "1N4002G", "C433393");
        diode_between(c, "d_adjust", d_adjust, adjust, regulated);
    }
}
