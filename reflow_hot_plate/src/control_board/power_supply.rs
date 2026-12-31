//! 24 V from the jack, 5 V from a step-down converter and 3.3 V from a linear regulator (the sheet `Power
//! Supply`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    parts::{Part, PartExt},
    subcircuit::{Interface, SubcircuitGenerator},
};

use super::{D_PWR, H_PWR};
use crate::parts::{
    BuckInductor, Capacitor0603, Fuse, Lmr38010, Polyfuse, PowerSwitch, SupplyJack, Tlv76133,
    Zener, between, diode, ordered, precise, test_point,
};

#[derive(Interface)]
pub struct PowerSupplyPorts<T = Node> {
    /// 24 V, after the fuse and the switch.
    pub v24: T,
    /// Also supplied from USB.
    pub v5: T,
    pub v3v3: T,
    pub gnd: T,
}

#[derive(Debug, Clone)]
pub struct PowerSupply;

impl SubcircuitGenerator for PowerSupply {
    type Options = ();
    type Interface = PowerSupplyPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: PowerSupplyPorts) {
        let PowerSupplyPorts { v24, v5, v3v3, gnd } = ports;

        let jack = c.instantiate_part(Named("jack", SupplyJack::new()));
        c.connect(jack.sleeve, gnd);
        c.connect(jack.mount, gnd);
        let fused = c.add_node();
        between(c, "fuse", Fuse::new(), jack.tip, fused);
        let switch = PowerSwitch::new().exclude_from_bom();
        between(c, "switch", switch, fused, v24);

        let vin = c.add_node();
        between(c, "polyfuse", Polyfuse::new(), v24, vin);
        between(c, "c_vin", for_24v("4u7"), vin, gnd);
        between(c, "c_vin_hf", for_24v("100n"), vin, gnd);

        let buck = c.instantiate_part(Named("buck", Lmr38010::new()));
        c.connect(buck.vin, vin);
        c.connect(buck.en, vin);
        c.connect(buck.gnd, gnd);
        c.connect(buck.ep, gnd);
        c.no_connect(buck.pg);
        // 1 MHz.
        between(c, "r_frequency", precise("25k5"), buck.rt, gnd);
        between(c, "c_boot", Capacitor0603::new("100n"), buck.boot, buck.sw);
        between(c, "l_buck", BuckInductor::new(), buck.sw, v5);
        // 1 V at `fb` for 5 V.
        between(c, "r_fb_top", precise("100k"), v5, buck.fb);
        between(c, "r_fb_bottom", precise("24k9"), buck.fb, gnd);

        for (name, value) in [
            ("c_5v1", "22u"),
            ("c_5v2", "22u"),
            ("c_5v3", "1u"),
            ("c_5v4", "100n"),
        ] {
            between(c, name, Capacitor0603::new(value), v5, gnd);
        }
        let clamp = ordered(Zener::new("5V6"), "BZT52H-C5V6,115");
        diode(c, "d_clamp", clamp, gnd, v5);

        let regulator = c.instantiate_part(Named("regulator", Tlv76133::new()));
        c.connect(regulator.vin, v5);
        c.connect(regulator.out, v3v3);
        c.connect(regulator.gnd, gnd);
        between(c, "c_3v3_hf", Capacitor0603::new("100n"), v3v3, gnd);
        between(c, "c_3v3", Capacitor0603::new("1u"), v3v3, gnd);

        for (name, node) in [
            ("tp_vin", vin),
            ("tp_rt", buck.rt),
            ("tp_sw", buck.sw),
            ("tp_fb", buck.fb),
            ("tp_5v", v5),
            ("tp_3v3", v3v3),
        ] {
            test_point(c, name, node);
        }

        c.label(vin, NetLabel::local("VIN"));
        c.label(buck.sw, NetLabel::local("SW"));
        for (node, class) in [
            (jack.tip, H_PWR),
            (fused, H_PWR),
            (vin, D_PWR),
            (buck.sw, D_PWR),
        ] {
            c.net_class(node, class);
        }

        // ERC does not see that a supply comes through a jack, a fuse or an inductor.
        for supply in [vin, v5, gnd] {
            c.power_flag(supply);
        }
    }
}

/// A capacitor on the 24 V.
fn for_24v(value: &str) -> impl Part + 'static {
    Capacitor0603::new(value).with_field("Rated Voltage", "35V")
}
