//! The unregulated supply: about 35 V from the transformer, and -5.1 V for the op-amps.

use cuprite_wire::{
    circuit::{CircuitBuilder, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{
    BulkElectrolytic, Bzx55c5v1, D1n4148, D1n5408, Electrolytic, PowerResistor, Resistor, between,
    diode,
};

#[derive(Interface)]
pub struct SupplyPorts<T = Node> {
    /// The secondary of the transformer, 24 V.
    pub ac1: T,
    pub ac2: T,
    /// Rectified and smoothed. The ripple is 6.4 V at 3 A.
    pub bus: T,
    /// -5.1 V, so that the output can go down to 0 V.
    pub negative: T,
    /// The negative end of the bridge. It is not the negative output: the shunt is between them.
    pub gnd: T,
}

#[derive(Debug, Clone)]
pub struct Supply;

impl SubcircuitGenerator for Supply {
    type Options = ();
    type Interface = SupplyPorts;

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: SupplyPorts) {
        let SupplyPorts {
            ac1,
            ac2,
            bus,
            negative,
            gnd,
        } = ports;
        diode(c, "d_bridge1", D1n5408::new(), ac1, bus);
        diode(c, "d_bridge2", D1n5408::new(), ac2, bus);
        diode(c, "d_bridge3", D1n5408::new(), gnd, ac1);
        diode(c, "d_bridge4", D1n5408::new(), gnd, ac2);
        between(c, "c_bulk", BulkElectrolytic::new("4700uF"), bus, gnd);
        between(c, "r_bleeder", PowerResistor::new("2.2k"), bus, gnd);

        // The charge pump: `c_pump` is charged while `ac2` is high, and pulls `c_negative` below GND
        // while it is low.
        let [pump_in, pump_out, raw_negative] = std::array::from_fn(|_| c.add_node());
        between(c, "r_pump", Resistor::new("82"), ac2, pump_in);
        between(c, "c_pump", Electrolytic::new("47uF"), pump_in, pump_out);
        diode(c, "d_pump1", D1n4148::new(), pump_out, gnd);
        diode(c, "d_pump2", D1n4148::new(), raw_negative, pump_out);
        let c_negative = Electrolytic::new("47uF");
        between(c, "c_negative", c_negative, gnd, raw_negative);
        between(c, "r_zener", Resistor::new("220"), raw_negative, negative);
        diode(c, "d_zener", Bzx55c5v1::new(), negative, gnd);

        // ERC does not see that a supply comes out of diodes and resistors.
        c.power_flag(bus);
        c.power_flag(negative);
    }
}
