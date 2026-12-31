//! The signals of the microcontroller that belong together, for `CircuitBuilder::connect_interface`.

use cuprite_wire::{circuit::Node, subcircuit::Interface};

/// The inputs of the gate driver.
#[derive(Interface)]
pub struct HalfBridgePwm<T = Node> {
    pub high: T,
    pub low: T,
}

/// Analog, from 0 V to 3.3 V.
#[derive(Interface)]
pub struct Measurements<T = Node> {
    /// The voltage of the solar side.
    pub v_solar: T,
    /// The voltage of the battery side.
    pub v_battery: T,
    /// The current of the main inductor, with the zero at `i_inductor_reference`.
    pub i_inductor: T,
    /// From the DAC of the microcontroller, as the current has two directions.
    pub i_inductor_reference: T,
    /// The current of the load, for the ADC.
    pub i_load: T,
    /// The same with less filtering, for a comparator that finds a short circuit.
    pub i_load_fast: T,
    pub temperature: T,
}

#[derive(Interface)]
pub struct CanSignals<T = Node> {
    pub tx: T,
    pub rx: T,
    /// High: standby.
    pub standby: T,
}

/// Named from the side of the microcontroller.
#[derive(Interface)]
pub struct Uart<T = Node> {
    pub tx: T,
    pub rx: T,
}

#[derive(Interface)]
pub struct I2c<T = Node> {
    pub scl: T,
    pub sda: T,
}

#[derive(Interface)]
pub struct Spi<T = Node> {
    pub sck: T,
    pub miso: T,
    pub mosi: T,
    pub cs: T,
}

/// What a UEXT connector has.
#[derive(Interface)]
pub struct UextSignals<T = Node> {
    pub uart: Uart<T>,
    pub i2c: I2c<T>,
    pub spi: Spi<T>,
}
