//! The connectors, but for those of the CAN bus and of the debugger.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        FuseHolder, PeripheralConnector, PlugInFuse, PowerTerminal, Resistor0603, UextConnector,
        between, for_100v,
    },
    signals::UextSignals,
};

#[derive(Interface)]
pub struct TerminalPorts<T = Node> {
    pub solar_pos: T,
    pub solar_neg: T,
    /// After the fuse.
    pub battery: T,
    pub load: T,
    pub gnd: T,
    /// The supply of the load before its switch, for a peripheral that is always on.
    pub always_on: T,
    pub peripheral_info: T,
}

/// The terminals for the panel, the battery and the load, and the fuse.
#[derive(Debug, Clone)]
pub struct Terminals;

impl SubcircuitGenerator for Terminals {
    type Options = ();
    type Interface = TerminalPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: TerminalPorts) {
        let TerminalPorts {
            solar_pos,
            solar_neg,
            battery,
            load,
            gnd,
            always_on,
            peripheral_info,
        } = ports;
        let fused = c.add_node();
        for (name, pos, neg) in [
            ("solar", solar_pos, solar_neg),
            ("battery", fused, gnd),
            ("load", load, gnd),
        ] {
            let terminal = c.instantiate_part(Named(name, PowerTerminal::new()));
            c.connect(terminal.pos, pos);
            c.connect(terminal.neg, neg);
        }
        between(c, "c_battery", for_100v("10nF"), fused, gnd);
        between(c, "fuse_holder", FuseHolder::new(), battery, fused);
        c.instantiate_part(Named("fuse", PlugInFuse::new()));

        let peripheral = c.instantiate_part(Named("peripheral", PeripheralConnector::new()));
        c.connect(peripheral.info, peripheral_info);
        c.connect(peripheral.gnd, gnd);
        c.connect(peripheral.supply, always_on);
        // ERC does not see that the ground comes from the battery.
        c.power_flag(gnd);
    }
}

#[derive(Interface)]
pub struct UextPorts<T = Node> {
    pub v3v3: T,
    pub gnd: T,
    pub signals: UextSignals<T>,
}

/// For extensions, such as a display.
#[derive(Debug, Clone)]
pub struct Uext;

impl SubcircuitGenerator for Uext {
    type Options = ();
    type Interface = UextPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: UextPorts) {
        let UextPorts { v3v3, gnd, signals } = ports;
        let connector = c.instantiate_part(Named("connector", UextConnector::new()));
        for (contact, node) in [
            (connector.v3v3, v3v3),
            (connector.gnd, gnd),
            (connector.txd, signals.uart.tx),
            (connector.rxd, signals.uart.rx),
            (connector.scl, signals.i2c.scl),
            (connector.sda, signals.i2c.sda),
            (connector.miso, signals.spi.miso),
            (connector.mosi, signals.spi.mosi),
            (connector.sck, signals.spi.sck),
            (connector.ssel, signals.spi.cs),
        ] {
            c.connect(contact, node);
        }
        let pull_up = || Resistor0603::new("2.2k");
        between(c, "r_scl", pull_up(), signals.i2c.scl, v3v3);
        between(c, "r_sda", pull_up(), signals.i2c.sda, v3v3);
    }
}
