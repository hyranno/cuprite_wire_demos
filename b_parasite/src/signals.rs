//! Signals that belong together.

use cuprite_wire::{circuit::Node, subcircuit::Interface};

#[derive(Interface)]
pub struct I2c<T = Node> {
    pub scl: T,
    pub sda: T,
}

/// Between the microcontroller and the capacitor in the soil.
#[derive(Interface)]
pub struct Soil<T = Node> {
    /// 500 kHz while it measures.
    pub pwm: T,
    /// A DC voltage, lower in wet soil.
    pub level: T,
}

/// Between the microcontroller and the light sensor.
#[derive(Interface)]
pub struct Light<T = Node> {
    /// A pin of the microcontroller supplies the sensor, only while it measures.
    pub supply: T,
    /// A DC voltage, higher in more light.
    pub level: T,
}
