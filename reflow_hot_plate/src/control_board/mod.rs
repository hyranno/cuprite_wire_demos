//! The control board: the microcontroller, the supplies, the sensors and the switch of the heater.

pub mod connectors;
pub mod heater_driver;
pub mod indicators;
pub mod mcu;
pub mod power_supply;
pub mod temperature;
pub mod usb;

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{Fiducial, Heatsink, MountingHole};
use connectors::{Aux, Panel};
use heater_driver::HeaterDriver;
use indicators::Indicators;
use mcu::Mcu;
use power_supply::PowerSupply;
use temperature::{Pt100, Thermocouple};
use usb::Usb;

/// The net classes of the original, for the layout: wide tracks for the current of the heater, less wide ones for the
/// supplies of the board, and those of the USB data. `differences.md` has their widths.
pub const H_PWR: &str = "H_PWR";
pub const D_PWR: &str = "D_PWR";
pub const USB_D: &str = "USB_D";

/// The connectors to the other two boards.
#[derive(Interface)]
pub struct ControlBoardPorts<T = Node> {
    /// The contacts of the cable to the front panel, from contact 1. Contact 1 here is contact 10 there.
    pub panel: [T; 10],
    /// The wires to the heatbed: 24 V, and the switched one.
    pub heater: [T; 2],
}

#[derive(Debug, Clone)]
pub struct ControlBoard;

impl SubcircuitGenerator for ControlBoard {
    type Options = ();
    type Interface = ControlBoardPorts;
    type ProbePoints = ();

    fn construct_subcircuit(
        &self,
        _options: &(),
        c: &mut CircuitBuilder,
        ports: ControlBoardPorts,
    ) {
        let supply = c.instantiate_subcircuit(Named("supply", PowerSupply));
        let mcu = c.instantiate_subcircuit(Named("mcu", Mcu));
        let panel = c.instantiate_subcircuit(Named("panel", Panel));
        let aux = c.instantiate_subcircuit(Named("aux", Aux));
        let indicators = c.instantiate_subcircuit(Named("indicators", Indicators));
        let usb = c.instantiate_subcircuit(Named("usb", Usb));
        let pt100 = c.instantiate_subcircuit(Named("pt100", Pt100));
        let thermocouple = c.instantiate_subcircuit(Named("thermocouple", Thermocouple));
        let heater = c.instantiate_subcircuit(Named("heater", HeaterDriver));

        for (node, supply) in [
            (mcu.v3v3, supply.v3v3),
            (panel.v3v3, supply.v3v3),
            (aux.v3v3, supply.v3v3),
            (indicators.v3v3, supply.v3v3),
            (pt100.v3v3, supply.v3v3),
            (thermocouple.v3v3, supply.v3v3),
            (usb.v5, supply.v5),
            (indicators.v24, supply.v24),
            (heater.v24, supply.v24),
            (usb.vdd, mcu.vdd),
        ] {
            c.connect(node, supply);
        }
        for gnd in [
            mcu.gnd,
            panel.gnd,
            aux.gnd,
            indicators.gnd,
            usb.gnd,
            pt100.gnd,
            thermocouple.gnd,
            heater.gnd,
        ] {
            c.connect(gnd, supply.gnd);
        }

        c.connect_interface(&mcu.panel, &panel.signals);
        c.connect_interface(&mcu.aux, &aux.signals);
        c.connect_interface(&mcu.leds, &indicators.stages);
        c.connect_interface(&mcu.usb, &usb.data);
        c.connect_interface(&mcu.thermocouple, &thermocouple.bus);
        c.connect(mcu.buzzer, indicators.buzzer);
        c.connect(mcu.pt100, pt100.out);
        c.connect(mcu.heater, heater.control);
        c.connect_interface(&panel.contacts, &ports.panel);
        c.connect_interface(&heater.heater, &ports.heater);

        for name in ["hole1", "hole2", "hole3", "hole4"] {
            c.instantiate_part(Named(name, MountingHole::new()));
        }
        c.instantiate_part(Named("fiducial", Fiducial::new()));
        let heatsink = c.instantiate_part(Named("heatsink", Heatsink::new()));
        c.no_connect(heatsink.p1);
        c.no_connect(heatsink.p2);

        for (node, name) in [
            (supply.v24, "+24V"),
            (supply.v5, "+5V"),
            (supply.v3v3, "+3.3V"),
            (supply.gnd, "GND"),
            (mcu.vdd, "VDD"),
        ] {
            c.label(node, NetLabel::global(name));
        }
        for (node, name) in [
            (mcu.panel.down, "BUTTON_DOWN"),
            (mcu.panel.up, "BUTTON_UP"),
            (mcu.panel.right, "BUTTON_RIGHT"),
            (mcu.panel.left, "BUTTON_LEFT"),
            (mcu.panel.status, "LED_STATUS"),
            (mcu.panel.scl, "LCD_SCL"),
            (mcu.panel.sda, "LCD_SDA"),
            (mcu.aux.scl, "I2C2_SCL"),
            (mcu.aux.sda, "I2C2_SDA"),
            (mcu.aux.cs, "SPI2_~{CS}"),
            (mcu.aux.sck, "SPI2_SCK"),
            (mcu.aux.miso, "SPI2_MISO"),
            (mcu.aux.mosi, "SPI2_MOSI"),
            (mcu.leds.preheat, "LED_PREHEAT"),
            (mcu.leds.soak, "LED_SOAK"),
            (mcu.leds.reflow, "LED_REFLOW"),
            (mcu.leds.cooling, "LED_COOLING"),
            (mcu.buzzer, "BUZZER"),
            (mcu.usb.dp, "USB_D+"),
            (mcu.usb.dm, "USB_D-"),
            (mcu.thermocouple.sck, "TC_SCK"),
            (mcu.thermocouple.cs, "TC_~{CS}"),
            (mcu.thermocouple.so, "TC_SO"),
            (mcu.pt100, "PT"),
            (mcu.heater, "HEATBED"),
        ] {
            c.label(node, NetLabel::local(name));
        }
        for (node, class) in [
            (supply.v24, H_PWR),
            (supply.v5, D_PWR),
            (supply.v3v3, D_PWR),
            (mcu.usb.dp, USB_D),
            (mcu.usb.dm, USB_D),
        ] {
            c.net_class(node, class);
        }
    }
}
