//! What is plugged into the board: the headers of the Feather format, the battery and the Qwiic
//! connector (sheet `Connectors`).

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    parts::PartExt,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{BatteryConnector, PinHeader12, PinHeader16, QwiicConnector},
    signals::{DigitalPorts, I2cPorts, SpiPorts, UartPorts},
};

/// The signals on the headers. Those of the microcontroller are in the same groups as in
/// [`crate::mcu::McuPorts`].
#[derive(Interface)]
pub struct HeaderPorts<T = Node> {
    pub gnd: T,
    pub vdd: T,
    pub vsys: T,
    pub battery: T,
    pub reset: T,
    /// GPIO1 of the PMIC.
    pub enable: T,
    pub ship_hold: T,
    pub uart: UartPorts<T>,
    pub spi: SpiPorts<T>,
    pub i2c: I2cPorts<T>,
    pub analog: [T; 6],
    pub digital: DigitalPorts<T>,
}

/// The signals of the header with 16 contacts, from contact 1. `None` is not connected.
pub const LONG_HEADER: [Option<&str>; 16] = [
    Some("reset"),
    Some("vdd"),
    None,
    Some("gnd"),
    Some("analog.0"),
    Some("analog.1"),
    Some("analog.2"),
    Some("analog.3"),
    Some("analog.4"),
    Some("analog.5"),
    Some("spi.sck"),
    Some("spi.mosi"),
    Some("spi.miso"),
    Some("uart.rx"),
    Some("uart.tx"),
    Some("ship_hold"),
];

/// The signals of the header with 12 contacts, from contact 1.
pub const SHORT_HEADER: [Option<&str>; 12] = [
    Some("battery"),
    Some("enable"),
    Some("vsys"),
    Some("digital.d13"),
    Some("digital.d12"),
    Some("digital.d11"),
    Some("digital.d10"),
    Some("digital.d9"),
    Some("digital.d6"),
    Some("digital.d5"),
    Some("i2c.scl"),
    Some("i2c.sda"),
];

/// The two pin headers along the sides of the board. They come without pins.
#[derive(Debug, Clone)]
pub struct Headers;

impl SubcircuitGenerator for Headers {
    type Options = ();
    type Interface = HeaderPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: HeaderPorts) {
        let long = c.instantiate_part(Named("long", PinHeader16::new().dnp().exclude_from_bom()));
        let short = c.instantiate_part(Named("short", PinHeader12::new().dnp().exclude_from_bom()));
        for (header, signals) in [(&*long, &LONG_HEADER[..]), (&*short, &SHORT_HEADER)] {
            for (index, signal) in signals.iter().enumerate() {
                let contact = header[&(index + 1).to_string()];
                match signal {
                    Some(signal) => {
                        let port = ports.value(signal).expect("a port of the block");
                        c.connect(contact, *port);
                    }
                    None => c.no_connect(contact),
                }
            }
        }
    }
}

#[derive(Interface)]
pub struct BatteryPorts<T = Node> {
    pub positive: T,
    pub gnd: T,
}

/// The connector of a lithium battery of one cell.
#[derive(Debug, Clone)]
pub struct Battery;

impl SubcircuitGenerator for Battery {
    type Options = ();
    type Interface = BatteryPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: BatteryPorts) {
        let connector = c.instantiate_part(Named("connector", BatteryConnector::new()));
        c.connect(connector.p1, ports.positive);
        c.connect(connector.p2, ports.gnd);
        c.connect(connector.mount, ports.gnd);
        // The battery is a supply, which ERC cannot see through the passive contacts.
        c.power_flag(ports.positive);
    }
}

#[derive(Interface)]
pub struct QwiicPorts<T = Node> {
    pub gnd: T,
    pub vdd: T,
    pub i2c: I2cPorts<T>,
}

/// I2C and supply for a Qwiic module.
#[derive(Debug, Clone)]
pub struct Qwiic;

impl SubcircuitGenerator for Qwiic {
    type Options = ();
    type Interface = QwiicPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: QwiicPorts) {
        let connector = c.instantiate_part(Named("connector", QwiicConnector::new()));
        for (contact, port) in [
            (connector.p1, ports.gnd),
            (connector.p2, ports.vdd),
            (connector.p3, ports.i2c.sda),
            (connector.p4, ports.i2c.scl),
            (connector.mount, ports.gnd),
        ] {
            c.connect(contact, port);
        }
    }
}
