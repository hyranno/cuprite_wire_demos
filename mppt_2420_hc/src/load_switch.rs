//! The switch of the load, and the measurement of its current (the sheet `Load switch`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Bc846b, Capacitor0603, Ina186, PowerMosfet, Resistor0603, ShuntResistor, Zener12V, between,
    diode, for_100v, test_point,
};

#[derive(Interface)]
pub struct LoadSwitchPorts<T = Node> {
    /// From the battery, after the shunt.
    pub supply: T,
    pub load: T,
    pub gnd: T,
    /// About 10 V above the battery while the charge pump runs. Without it the load is off.
    pub charge_pump: T,
    /// High: off.
    pub disable: T,
}

#[derive(Debug, Clone)]
pub struct LoadSwitch;

impl SubcircuitGenerator for LoadSwitch {
    type Options = ();
    type Interface = LoadSwitchPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: LoadSwitchPorts) {
        let LoadSwitchPorts {
            supply,
            load,
            gnd,
            charge_pump,
            disable,
        } = ports;
        let q = c.instantiate_part(Named("q_load", PowerMosfet::new()));
        c.connect(q.d, supply);
        c.connect(q.s, load);
        between(c, "r_gate_on", Resistor0603::new("100k"), charge_pump, q.g);
        between(c, "r_gate_off", Resistor0603::new("1M"), q.g, load);
        diode(c, "d_gate", Zener12V::new(), load, q.g);

        // `disable` pulls the gate to GND. It needs no resistor, as there is no charge pump during a reset either.
        let q_off = c.instantiate_part(Named("q_disable", Bc846b::new()));
        between(c, "r_base", Resistor0603::new("2.2k"), disable, q_off.b);
        between(c, "r_disable", Resistor0603::new("10k"), q_off.c, q.g);
        c.connect(q_off.e, gnd);

        between(c, "c_load", for_100v("10nF"), load, gnd);
        test_point(c, "tp_load", load);
        // For the simulations.
        c.sim_alias(q.g, "GATE");
    }
}

#[derive(Interface)]
pub struct LoadCurrentPorts<T = Node> {
    pub battery: T,
    /// The current flows from the battery to here.
    pub supply: T,
    pub v3v3: T,
    pub gnd: T,
    pub out: T,
    pub fast: T,
}

/// 50 mV for 1 A.
#[derive(Debug, Clone)]
pub struct LoadCurrent;

impl SubcircuitGenerator for LoadCurrent {
    type Options = ();
    type Interface = LoadCurrentPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: LoadCurrentPorts) {
        let LoadCurrentPorts {
            battery,
            supply,
            v3v3,
            gnd,
            out,
            fast,
        } = ports;
        between(c, "shunt", ShuntResistor::new(), supply, battery);
        let amp = c.instantiate_part(Named("amp", Ina186::new()));
        c.connect(amp.in_p, battery);
        c.connect(amp.in_n, supply);
        c.connect(amp.vs, v3v3);
        c.connect(amp.gnd, gnd);
        c.connect(amp.reference, gnd);
        between(c, "c_amp", Capacitor0603::new("100nF"), v3v3, gnd);

        between(c, "r_out", Resistor0603::new("2.2k"), amp.out, out);
        between(c, "c_out", for_100v("10nF"), out, gnd);
        test_point(c, "tp", out);

        // For the comparator COMP2, which compares with the internal reference of 1.2 V.
        between(c, "r_fast_upper", Resistor0603::new("10k"), fast, amp.out);
        // The original has the footprint of a capacitor here.
        let lower = Resistor0603::new("8.2k").with_footprint("LibreSolar:C_0603_1608");
        between(c, "r_fast_lower", lower, gnd, fast);
        between(c, "c_fast", for_100v("10nF"), fast, gnd);
    }
}
