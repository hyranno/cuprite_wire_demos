//! The light.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{LightSensor as Phototransistor, between, resistor},
    signals::Light,
};

#[derive(Interface)]
pub struct LightPorts<T = Node> {
    pub gnd: T,
    pub signals: Light<T>,
}

#[derive(Debug, Clone)]
pub struct LightSensor;

impl SubcircuitGenerator for LightSensor {
    type Options = ();
    type Interface = LightPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: LightPorts) {
        let Light { supply, level } = ports.signals;
        let sensor = c.instantiate_part(Named("sensor", Phototransistor::new()));
        c.connect(sensor.collector, supply);
        c.connect(sensor.emitter, level);
        between(c, "r_load", resistor("470"), ports.gnd, level);
    }
}
