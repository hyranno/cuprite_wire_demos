//! The mute relay: it shorts both outputs until `relay_on` has been high for a while.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    spice::{SpiceElement, SpicePartInfo, variation::Tolerance},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Bcv49, Capacitor1206, MuteRelay, Trimmer, between, d_1n4004, diode_between, ordered, r_100k,
    uni_royal,
};

#[derive(Interface)]
pub struct MutePorts<T = Node> {
    /// 21 V, for the coil.
    pub supply: T,
    pub gnd: T,
    /// From the turntable: high to let the sound through.
    pub relay_on: T,
    pub left: T,
    pub right: T,
}

#[derive(Debug, Clone)]
pub struct Mute {
    /// Where the trimmer is set, from 0 (the shortest delay) to 1. Only for the simulation.
    pub delay_setting: f64,
}

impl Default for Mute {
    /// In the middle. The original leaves the setting to who builds the board.
    fn default() -> Self {
        Self { delay_setting: 0.5 }
    }
}

impl SubcircuitGenerator for Mute {
    type Options = ();
    type Interface = MutePorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: MutePorts) {
        let relay = ordered(MuteRelay::new(), "OMRON", "G6K-2F-Y-TR DC24", "C5278023");
        let relay = c.instantiate_part(Named("relay", relay));
        // Without current in the coil the outputs are at GND.
        for (contact, node) in [
            (relay.nc1, ports.right),
            (relay.com1, ports.gnd),
            (relay.nc2, ports.left),
            (relay.com2, ports.gnd),
            (relay.coil_pos, ports.supply),
        ] {
            c.connect(contact, node);
        }
        for contact in [relay.no1, relay.no2] {
            c.no_connect(contact);
        }

        let switch = ordered(Bcv49::new(), "Diodes Incorporated", "BCV49TA", "C526472");
        let switch = c.instantiate_part(Named("switch", switch));
        c.connect(switch.c, relay.coil_neg);
        c.connect(switch.e, ports.gnd);
        c.sim_alias(relay.coil_neg, "COIL");
        // For the current of the coil when the transistor opens.
        diode_between(c, "d_coil", d_1n4004(), relay.coil_neg, ports.supply);

        self.delay(c, switch.b, &ports);
    }
}

impl Mute {
    /// Charges a capacitor at the base slowly, and discharges it at once when `relay_on` goes low.
    fn delay(&self, c: &mut CircuitBuilder, base: Node, ports: &MutePorts) {
        let trimmer = ordered(Trimmer::new("1M"), "Bourns", "3314G-1-105E", "C780218")
            .with_spice_params([("position", self.delay_setting.to_string())]);
        let trimmer = c.instantiate_part(Named("trimmer", trimmer));
        between(c, "r_delay", r_100k(), ports.relay_on, trimmer.p3);
        c.connect(trimmer.wiper, base);
        c.no_connect(trimmer.p1);

        // The value has the rated voltage in it, so what to simulate is given separately.
        let c_delay = Capacitor1206::new("100uF")
            .with_value("100uF/6.3V")
            .with_spice(SpicePartInfo::element(SpiceElement::new(
                'C',
                ["1", "2"],
                "100u",
            )))
            .with_tolerance(Tolerance::percent(20.0));
        let c_delay = ordered(c_delay, "Chinocera", "HGC1206R5107M100NSPJ", "C7432784");
        let low = c.add_node();
        between(c, "c_delay", c_delay, base, low);
        let r_low = uni_royal("1k", "1206W4F1001T5E", "C4410");
        between(c, "r_low", r_low, ports.gnd, low);
        diode_between(c, "d_discharge", d_1n4004(), base, ports.relay_on);
    }
}
