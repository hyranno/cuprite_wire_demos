//! The signals that belong together. Two blocks that share a group have a field of the same type, and are
//! connected with `CircuitBuilder::connect_interface`, which leaves no signal out.

use cuprite_wire::{circuit::Node, subcircuit::Interface};

#[derive(Interface)]
pub struct SpiPorts<T = Node> {
    pub sck: T,
    pub mosi: T,
    pub miso: T,
}

#[derive(Interface)]
pub struct I2cPorts<T = Node> {
    pub sda: T,
    pub scl: T,
}

/// The names are those of the microcontroller of the board in every block: it receives on `rx`.
#[derive(Interface)]
pub struct UartPorts<T = Node> {
    pub rx: T,
    pub tx: T,
}

/// The digital pins of the Feather format that the board has. The numbers are not consecutive.
#[derive(Interface)]
pub struct DigitalPorts<T = Node> {
    pub d5: T,
    pub d6: T,
    pub d9: T,
    pub d10: T,
    /// Also the user button, which connects it to GND.
    pub d11: T,
    pub d12: T,
    pub d13: T,
}
