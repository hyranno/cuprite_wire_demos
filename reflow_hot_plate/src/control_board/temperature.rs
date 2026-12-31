//! The two sensors of the heatbed: a PT100 and a thermocouple (the sheet `Temperature Sensors`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        Capacitor0603, Max6675, Resistor0603, RtdConnector, ThermocoupleConnector, between,
        filter_amplifier, instrumentation_amplifier, precise, test_point,
    },
    signals::ThermocoupleBus,
};

#[derive(Interface)]
pub struct Pt100Ports<T = Node> {
    pub v3v3: T,
    pub gnd: T,
    /// The three wires of the sensor. The second and the third are at the same end of it.
    pub wires: [T; 3],
    /// 6 times the voltage of the bridge, filtered.
    pub out: T,
}

/// A bridge, an instrumentation amplifier and a low-pass filter.
#[derive(Debug, Clone)]
pub struct Pt100;

impl SubcircuitGenerator for Pt100 {
    type Options = ();
    type Interface = Pt100Ports;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: Pt100Ports) {
        let Pt100Ports {
            v3v3,
            gnd,
            wires,
            out,
        } = ports;
        let connector = c.instantiate_part(Named("connector", RtdConnector::new()));
        for (contact, wire) in [connector.p1, connector.p2, connector.p3]
            .into_iter()
            .zip(wires)
        {
            c.connect(contact, wire);
        }
        let [in_p, sense, ground_wire] = wires;
        c.connect(ground_wire, gnd);

        let in_n = c.add_node();
        between(c, "r_bridge_sensor", precise("1k"), v3v3, in_p);
        between(c, "r_bridge_top", precise("1k"), v3v3, in_n);
        between(c, "r_bridge_bottom", precise("100R"), in_n, sense);

        // Gain: 1 + 4.99 kΩ / 1 kΩ.
        let amp = c.instantiate_part(Named("amp", instrumentation_amplifier()));
        c.connect(amp.in_p, in_p);
        c.connect(amp.in_n, in_n);
        c.connect(amp.vref, gnd);
        c.connect(amp.vdd, v3v3);
        c.connect(amp.en, v3v3);
        c.connect(amp.vss, gnd);
        between(c, "r_gain_top", precise("4k99"), amp.vfg, amp.out);
        between(c, "r_gain_bottom", precise("1k"), gnd, amp.vfg);
        between(c, "c_amp", Capacitor0603::new("100n"), v3v3, gnd);

        // Sallen-Key with two equal poles at 482 Hz, so -6 dB there and -3 dB at 310 Hz.
        let filter = c.instantiate_part(Named("filter", filter_amplifier()));
        c.connect(filter.vdd, v3v3);
        c.connect(filter.vss, gnd);
        c.connect(filter.in_n, filter.out);
        c.connect(filter.out, out);
        let middle = c.add_node();
        between(c, "r_filter1", Resistor0603::new("3k3"), amp.out, middle);
        let r_filter2 = Resistor0603::new("3k3");
        between(c, "r_filter2", r_filter2, middle, filter.in_p);
        between(c, "c_feedback", Capacitor0603::new("100n"), middle, out);
        between(c, "c_filter", Capacitor0603::new("100n"), filter.in_p, gnd);
        between(c, "c_opamp", Capacitor0603::new("100n"), v3v3, gnd);

        for (name, node) in [
            ("tp_in_p", in_p),
            ("tp_in_n", in_n),
            ("tp_amp", amp.out),
            ("tp_fg", amp.vfg),
            ("tp_out", out),
        ] {
            test_point(c, name, node);
        }
        c.label(in_p, NetLabel::local("IN+"));
        c.label(in_n, NetLabel::local("IN-"));
    }
}

#[derive(Interface)]
pub struct ThermocouplePorts<T = Node> {
    pub v3v3: T,
    pub gnd: T,
    /// Chromel (+) and alumel (-).
    pub wires: [T; 2],
    pub bus: ThermocoupleBus<T>,
}

#[derive(Debug, Clone)]
pub struct Thermocouple;

impl SubcircuitGenerator for Thermocouple {
    type Options = ();
    type Interface = ThermocouplePorts;
    type ProbePoints = ();

    fn construct_subcircuit(
        &self,
        _options: &(),
        c: &mut CircuitBuilder,
        ports: ThermocouplePorts,
    ) {
        let ThermocouplePorts {
            v3v3,
            gnd,
            wires: [positive, negative],
            bus,
        } = ports;
        let connector = c.instantiate_part(Named("connector", ThermocoupleConnector::new()));
        c.connect(connector.p1, positive);
        c.connect(connector.p2, negative);
        // The converter finds an open thermocouple only with T- at GND.
        c.connect(negative, gnd);

        let converter = c.instantiate_part(Named("converter", Max6675::new()));
        c.connect(converter.t_pos, positive);
        c.connect(converter.t_neg, negative);
        c.connect(converter.vcc, v3v3);
        c.connect(converter.gnd, gnd);
        c.connect(converter.sck, bus.sck);
        c.connect(converter.cs, bus.cs);
        c.connect(converter.so, bus.so);
        c.no_connect(converter.nc);
        between(c, "c_converter", Capacitor0603::new("100n"), v3v3, gnd);
        test_point(c, "tp_positive", positive);
    }
}
