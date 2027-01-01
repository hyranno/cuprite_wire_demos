//! Temperature and humidity of the air.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{Shtc3, between, capacitor, resistor},
    signals::I2c,
};

#[derive(Interface)]
pub struct ClimatePorts<T = Node> {
    pub v3: T,
    pub gnd: T,
    pub i2c: I2c<T>,
}

#[derive(Debug, Clone)]
pub struct ClimateSensor;

impl SubcircuitGenerator for ClimateSensor {
    type Options = ();
    type Interface = ClimatePorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: ClimatePorts) {
        let ClimatePorts { v3, gnd, i2c } = ports;
        let sensor = c.instantiate_part(Named("sensor", Shtc3::new()));
        c.connect(sensor.vdd, v3);
        c.connect(sensor.vss, gnd);
        c.connect(sensor.scl, i2c.scl);
        c.connect(sensor.sda, i2c.sda);
        // The pad below the chip.
        c.no_connect(sensor.nc);
        between(c, "r_scl", resistor("10k"), v3, i2c.scl);
        between(c, "r_sda", resistor("10k"), i2c.sda, v3);
        // The only capacitor of the supply on the whole board.
        between(c, "c_supply", capacitor("100n"), v3, gnd);
    }
}
