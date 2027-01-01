//! The supplies: 5 V of the multimeter to 3.3 V, and that to 1.2 V (on the sheet `fpga`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    Capacitor1u, Capacitor100n, GreenLed, Ldk130m33, Resistor330, Tlv71312, between, test_point,
};

#[derive(Interface)]
pub struct SupplyPorts<T = Node> {
    pub v5: T,
    pub gnd: T,
    /// For the pins of the FPGA, and everything else.
    pub v3v3: T,
    /// For the core of the FPGA.
    pub v1v2: T,
}

#[derive(Debug, Clone)]
pub struct Supply;

impl SubcircuitGenerator for Supply {
    type Options = ();
    type Interface = SupplyPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: SupplyPorts) {
        let SupplyPorts {
            v5,
            gnd,
            v3v3,
            v1v2,
        } = ports;
        let regulator = c.instantiate_part(Named("regulator_3v3", Ldk130m33::new()));
        c.connect(regulator.input, v5);
        c.connect(regulator.enable, v5);
        c.connect(regulator.gnd, gnd);
        c.connect(regulator.output, v3v3);
        between(c, "c_5v", Capacitor1u::new(), v5, gnd);
        between(c, "c_3v3", Capacitor1u::new(), v3v3, gnd);
        between(c, "c_bypass", Capacitor100n::new(), regulator.bypass, gnd);

        let regulator = c.instantiate_part(Named("regulator_1v2", Tlv71312::new()));
        c.connect(regulator.input, v3v3);
        c.connect(regulator.enable, v3v3);
        c.connect(regulator.gnd, gnd);
        c.connect(regulator.output, v1v2);
        c.no_connect(regulator.nc);
        between(c, "c_1v2", Capacitor1u::new(), v1v2, gnd);

        let led = c.instantiate_part(Named("led", GreenLed::new()));
        between(c, "r_led", Resistor330::new(), v3v3, led.a);
        c.connect(led.k, gnd);
        test_point(c, "tp_3v3", "5280", v3v3);
    }
}
