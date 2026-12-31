//! What the microcontroller measures: the voltages, the current of the main inductor and the temperature.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Capacitor0603, Ina186, Resistor0603, ShuntResistor, Thermistor, between, test_point,
};

#[derive(Interface)]
pub struct VoltagePorts<T = Node> {
    pub voltage: T,
    pub gnd: T,
    pub out: T,
}

/// A divider of 100 kΩ and `lower`, with a filter.
#[derive(Debug, Clone)]
pub struct Voltage {
    pub lower: &'static str,
}

impl SubcircuitGenerator for Voltage {
    type Options = ();
    type Interface = VoltagePorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: VoltagePorts) {
        let VoltagePorts { voltage, gnd, out } = ports;
        between(c, "r_upper", Resistor0603::new("100k"), voltage, out);
        between(c, "r_lower", Resistor0603::new(self.lower), out, gnd);
        between(c, "c_filter", Capacitor0603::new("10nF"), out, gnd);
        test_point(c, "tp", out);
    }
}

#[derive(Interface)]
pub struct InductorCurrentPorts<T = Node> {
    /// The current flows from here ...
    pub inductor: T,
    /// ... to here while the battery is charged.
    pub battery: T,
    pub v3v3: T,
    pub gnd: T,
    /// The output for no current.
    pub reference: T,
    pub out: T,
}

/// 50 mV for 1 A.
#[derive(Debug, Clone)]
pub struct InductorCurrent;

impl SubcircuitGenerator for InductorCurrent {
    type Options = ();
    type Interface = InductorCurrentPorts;
    type ProbePoints = ();

    fn construct_subcircuit(
        &self,
        _options: &(),
        c: &mut CircuitBuilder,
        ports: InductorCurrentPorts,
    ) {
        let InductorCurrentPorts {
            inductor,
            battery,
            v3v3,
            gnd,
            reference,
            out,
        } = ports;
        between(c, "shunt", ShuntResistor::new(), battery, inductor);

        let amp = c.instantiate_part(Named("amp", Ina186::new()));
        c.connect(amp.vs, v3v3);
        c.connect(amp.gnd, gnd);
        c.connect(amp.reference, reference);
        between(c, "c_amp", Capacitor0603::new("100nF"), v3v3, gnd);
        between(c, "r_in_p", Resistor0603::new("10R"), inductor, amp.in_p);
        between(c, "r_in_n", Resistor0603::new("10R"), battery, amp.in_n);
        between(c, "c_in", Capacitor0603::new("1nF"), amp.in_p, amp.in_n);

        between(c, "r_out", Resistor0603::new("1k"), amp.out, out);
        between(c, "c_out", Capacitor0603::new("1nF"), out, gnd);
        test_point(c, "tp", out);
    }
}

#[derive(Interface)]
pub struct TemperaturePorts<T = Node> {
    pub v3v3: T,
    pub gnd: T,
    pub out: T,
}

/// Of the board. The voltage falls when it gets warmer.
#[derive(Debug, Clone)]
pub struct Temperature;

impl SubcircuitGenerator for Temperature {
    type Options = ();
    type Interface = TemperaturePorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: TemperaturePorts) {
        let TemperaturePorts { v3v3, gnd, out } = ports;
        between(c, "r_upper", Resistor0603::new("10k"), v3v3, out);
        between(c, "thermistor", Thermistor::new(), out, gnd);
        between(c, "c_filter", Capacitor0603::new("100nF"), out, gnd);
        test_point(c, "tp", out);
    }
}
