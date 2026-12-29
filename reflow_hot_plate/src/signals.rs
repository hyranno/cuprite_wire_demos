//! The signals of the control board that belong together, for `CircuitBuilder::connect_interface`.

use cuprite_wire::{circuit::Node, subcircuit::Interface};

/// Between the microcontroller and the front panel.
#[derive(Interface)]
pub struct PanelSignals<T = Node> {
    /// The buttons connect them to GND.
    pub down: T,
    pub up: T,
    pub right: T,
    pub left: T,
    pub status: T,
    /// I²C, for the display.
    pub scl: T,
    pub sda: T,
}

/// An I²C bus and an SPI bus on a header, for extensions.
#[derive(Interface)]
pub struct AuxSignals<T = Node> {
    pub scl: T,
    pub sda: T,
    pub cs: T,
    pub sck: T,
    pub miso: T,
    pub mosi: T,
}

/// The LEDs that show the stage of the soldering.
#[derive(Interface)]
pub struct StageLeds<T = Node> {
    pub preheat: T,
    pub soak: T,
    pub reflow: T,
    pub cooling: T,
}

#[derive(Interface)]
pub struct UsbData<T = Node> {
    /// D+
    pub dp: T,
    /// D-
    pub dm: T,
}

/// The converter of the thermocouple is read only.
#[derive(Interface)]
pub struct ThermocoupleBus<T = Node> {
    pub sck: T,
    pub cs: T,
    pub so: T,
}
