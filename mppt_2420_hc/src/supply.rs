//! The supplies of the board itself (the sheet `Power supply`): from the panel or the battery to 12 V and 3.3 V, and a charge
//! pump for the gate of the load switch.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    parts::{Part, PartExt},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Bas70x04, Bc846b, Bc856b, BuckInductor, Buk98180, CONFIG, Capacitor0603, Capacitor0805,
    Capacitor1210, D1n4148, FilterInductor, HV_SUPPLY, Lmr16006x, Resistor0603, Ss16fp, Zener12V,
    Zener47V, between, diode, ordered, test_point,
};

#[derive(Interface)]
pub struct SelectorPorts<T = Node> {
    pub solar_pos: T,
    pub battery: T,
    pub gnd: T,
    pub charge_pump: T,
    /// The higher one of the battery and, until the charge pump runs, the panel (at most about 45 V).
    pub out: T,
}

/// Selects what supplies the board. The battery always can. The panel starts the board when the battery has switched itself off.
#[derive(Debug, Clone)]
pub struct Selector;

impl SubcircuitGenerator for Selector {
    type Options = ();
    type Interface = SelectorPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: SelectorPorts) {
        let SelectorPorts {
            solar_pos,
            battery,
            gnd,
            charge_pump,
            out,
        } = ports;
        diode(c, "d_battery", D1n4148::new(), battery, out);

        // A source follower, whose Zener diode limits the output.
        let q = c.instantiate_part(Named("q_solar", Buk98180::new()));
        c.connect(q.d, solar_pos);
        c.connect(q.s, out);
        between(c, "r_gate", hv_supply("100k"), q.g, solar_pos);
        diode(c, "d_limit", Zener47V::new(), gnd, q.g);

        // The charge pump runs: pulls the gate to the battery, as a lower voltage loses less in the 12 V supply.
        let off = Bc846b::new().with_field(CONFIG, HV_SUPPLY);
        let off = c.instantiate_part(Named("q_solar_off", off));
        c.connect(off.e, battery);
        between(c, "r_solar_off", hv_supply("1k"), off.c, q.g);
        between(c, "r_base", hv_supply("100k"), off.b, charge_pump);
        between(c, "r_base_emitter", hv_supply("10k"), battery, off.b);

        between(c, "c_out1", Capacitor0805::new("1µF"), out, gnd);
        let c_out2 = Capacitor0603::new("1µF");
        let c_out2 = ordered(c_out2, "Yageo", "CC0805KKX7R9BB105", "50V, X7R");
        between(c, "c_out2", c_out2, out, gnd);
        test_point(c, "tp", out);
        // ERC does not see that a supply comes through a diode or a transistor.
        c.power_flag(out);
    }
}

fn hv_supply(value: &str) -> impl Part + use<> {
    Resistor0603::new(value).with_field(CONFIG, HV_SUPPLY)
}

#[derive(Interface)]
pub struct Supply3v3Ports<T = Node> {
    pub input: T,
    pub gnd: T,
    pub v3v3: T,
}

/// A step-down converter.
#[derive(Debug, Clone)]
pub struct Supply3v3;

impl SubcircuitGenerator for Supply3v3 {
    type Options = ();
    type Interface = Supply3v3Ports;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: Supply3v3Ports) {
        let Supply3v3Ports { input, gnd, v3v3 } = ports;
        let buck = c.instantiate_part(Named("buck", Lmr16006x::new()));
        between(c, "l_input", FilterInductor::new(), input, buck.vin);
        between(c, "c_input", Capacitor1210::new(), buck.vin, gnd);
        c.connect(buck.en, buck.vin);
        c.connect(buck.gnd, gnd);
        between(c, "c_boot", Capacitor0603::new("100nF"), buck.cb, buck.sw);
        diode(c, "d_buck", Ss16fp::new(), gnd, buck.sw);
        between(c, "l_buck", BuckInductor::new(), buck.sw, v3v3);
        // 0.765 V at `fb`.
        between(c, "r_fb_upper", Resistor0603::new("33k"), v3v3, buck.fb);
        between(c, "r_fb_lower", Resistor0603::new("10k"), buck.fb, gnd);
        for name in ["c_out1", "c_out2"] {
            let part = Capacitor0805::new("10µF");
            let part = ordered(part, "Murata", "GRM21BR61E106KA73L", "25V, X5R");
            between(c, name, part, v3v3, gnd);
        }
        test_point(c, "tp", v3v3);
        c.power_flag(buck.vin);
        c.power_flag(v3v3);
    }
}

#[derive(Interface)]
pub struct Supply12vPorts<T = Node> {
    pub input: T,
    pub gnd: T,
    pub v12: T,
}

/// An emitter follower, for the gate driver and the charge pump. It gives 12 V less the base-emitter voltage.
#[derive(Debug, Clone)]
pub struct Supply12v;

impl SubcircuitGenerator for Supply12v {
    type Options = ();
    type Interface = Supply12vPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: Supply12vPorts) {
        let Supply12vPorts { input, gnd, v12 } = ports;
        let q = c.instantiate_part(Named("q", Bc846b::new()));
        c.connect(q.c, input);
        c.connect(q.e, v12);
        between(c, "r_zener", Resistor0603::new("10k"), q.b, input);
        diode(c, "d_zener", Zener12V::new(), gnd, q.b);
        let c_out = Capacitor0603::new("4.7µF");
        let c_out = ordered(c_out, "Wurth Electronics", "885012107018", "25V, X5R");
        between(c, "c_out", c_out, v12, gnd);
        test_point(c, "tp", v12);
        c.power_flag(v12);
    }
}

#[derive(Interface)]
pub struct ChargePumpPorts<T = Node> {
    pub battery: T,
    pub v12: T,
    pub gnd: T,
    /// A square wave from the microcontroller.
    pub clock: T,
    /// About 10 V above the battery.
    pub out: T,
}

#[derive(Debug, Clone)]
pub struct ChargePump;

impl SubcircuitGenerator for ChargePump {
    type Options = ();
    type Interface = ChargePumpPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: ChargePumpPorts) {
        let ChargePumpPorts {
            battery,
            v12,
            gnd,
            clock,
            out,
        } = ports;
        let level = c.instantiate_part(Named("q_level", Bc846b::new()));
        between(c, "r_clock", Resistor0603::new("10k"), level.b, clock);
        c.connect(level.e, gnd);
        between(c, "r_level", Resistor0603::new("100k"), level.c, battery);

        // Two emitter followers move `switch` between GND and the battery.
        let upper = c.instantiate_part(Named("q_upper", Bc846b::new()));
        let lower = c.instantiate_part(Named("q_lower", Bc856b::new()));
        between(c, "r_base", Resistor0603::new("1k"), level.c, upper.b);
        c.connect(lower.b, upper.b);
        c.connect(upper.c, battery);
        c.connect(lower.c, gnd);
        let switch = upper.e;
        c.connect(lower.e, switch);

        let diodes = c.instantiate_part(Named("diodes", Bas70x04::new()));
        c.connect(diodes.a, v12);
        c.connect(diodes.k, out);
        between(
            c,
            "c_pump",
            Capacitor0603::new("10nF"),
            diodes.middle,
            switch,
        );
        between(c, "c_out", Capacitor0603::new("100nF"), out, battery);
        test_point(c, "tp", out);
        c.label(switch, NetLabel::local("CP_SW"));
    }
}
