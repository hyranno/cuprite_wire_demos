//! The RoyalBlue54L Feather of Lord's Boards, rewritten with cuprite_wire. An unofficial rewrite:
//! see `NOTICE`.

pub mod connectors;
pub mod debugger;
pub mod mcu;
pub mod parts;
pub mod pmic;
pub mod signals;
pub mod usb;

use cuprite_wire::{
    circuit::{BuiltCircuit, CircuitBuilder, Named, References},
    naming::NetLabel,
    parts::PartExt,
};

use connectors::{Battery, Headers, Qwiic};
use debugger::Debugger;
use mcu::Mcu;
use parts::MountingHole;
use pmic::Pmic;
use usb::Usb;

/// The whole board, but for the logo of Lord's Boards, with the references of the original.
pub fn board() -> BuiltCircuit {
    circuit().build(&()).with_references(references())
}

/// The table `[refs]` of `refs.toml`, which the comparison with the original reads too.
fn references() -> References {
    let config: toml::Table = include_str!("../refs.toml").parse().expect("valid TOML");
    let refs = config["refs"].as_table().expect("[refs] is a table");
    refs.iter()
        .map(|(path, reference)| (path, reference.as_str().expect("a reference is a string")))
        .collect()
}

fn circuit() -> CircuitBuilder {
    let mut board = CircuitBuilder::new();
    let usb = board.instantiate_subcircuit(Named("usb", Usb));
    let pmic = board.instantiate_subcircuit(Named("pmic", Pmic));
    let debugger = board.instantiate_subcircuit(Named("debugger", Debugger));
    let mcu = board.instantiate_subcircuit(Named("mcu", Mcu));
    let headers = board.instantiate_subcircuit(Named("headers", Headers));
    let battery = board.instantiate_subcircuit(Named("battery", Battery));
    let qwiic = board.instantiate_subcircuit(Named("qwiic", Qwiic));
    for (a, b) in [
        (usb.gnd, pmic.gnd),
        (usb.vbus, pmic.usb_vbus),
        (usb.cc1, pmic.usb_cc1),
        (usb.cc2, pmic.usb_cc2),
        (debugger.gnd, pmic.gnd),
        // Behind the input protection of the PMIC.
        (debugger.vbus, pmic.vbus_out),
        (debugger.target_vdd, pmic.vdd),
        (debugger.usb_dp, usb.dp),
        (debugger.usb_dm, usb.dm),
        (mcu.gnd, pmic.gnd),
        (mcu.vdd, pmic.vdd),
        (mcu.reset, debugger.reset),
        (mcu.swdio, debugger.swdio),
        (mcu.swdclk, debugger.swdclk),
        (mcu.pmic_interrupt, pmic.interrupt),
        (battery.positive, pmic.battery),
        (battery.gnd, pmic.gnd),
        (qwiic.gnd, pmic.gnd),
        (qwiic.vdd, pmic.vdd),
        (headers.gnd, pmic.gnd),
        (headers.vdd, pmic.vdd),
        (headers.vsys, pmic.vsys),
        (headers.battery, pmic.battery),
        (headers.enable, pmic.enable),
        (headers.ship_hold, pmic.ship_hold),
        (headers.reset, mcu.reset),
    ] {
        board.connect(a, b);
    }
    board.connect_interface(&mcu.uart, &debugger.uart);
    board.connect_interface(&mcu.pmic_i2c, &pmic.i2c);
    board.connect_interface(&mcu.i2c, &qwiic.i2c);
    board.connect_interface(&mcu.i2c, &headers.i2c);
    board.connect_interface(&mcu.uart, &headers.uart);
    board.connect_interface(&mcu.spi, &headers.spi);
    board.connect_interface(&mcu.analog, &headers.analog);
    board.connect_interface(&mcu.digital, &headers.digital);
    // GND is the reference of the USB supply and of the battery, whose contacts are passive.
    board.power_flag(pmic.gnd);

    for number in 1..=4 {
        let hole = MountingHole::new().dnp().exclude_from_bom();
        board.instantiate_part(Named(&format!("hole{number}"), hole));
    }

    for (node, name) in [
        (pmic.gnd, "GND"),
        (pmic.battery, "+BATT"),
        (pmic.vbus_out, "VBUS"),
        (pmic.vsys, "VSYS"),
        (pmic.vdd, "VDD"),
    ] {
        board.label(node, NetLabel::global(name));
    }
    for (node, name) in [
        (usb.vbus, "USB.VBUS"),
        (usb.cc1, "USB.CC1"),
        (usb.cc2, "USB.CC2"),
        (usb.dp, "D+"),
        (usb.dm, "D-"),
        (debugger.uart.rx, "UART.RX"),
        (debugger.uart.tx, "UART.TX"),
        (debugger.reset, "SWD_TRG.~{RESET}"),
        (debugger.swdio, "SWD_TRG.SWDIO"),
        (debugger.swdclk, "SWD_TRG.SWDCLK"),
        (pmic.i2c.sda, "NPM1300.SDA"),
        (pmic.i2c.scl, "NPM1300.SCL"),
        (pmic.interrupt, "NPM1300.INT"),
        (mcu.i2c.sda, "I2C.SDA"),
        (mcu.i2c.scl, "I2C.SCL"),
        (mcu.spi.sck, "SPI.SCK"),
        (mcu.spi.mosi, "SPI.MOSI"),
        (mcu.spi.miso, "SPI.MISO"),
        (mcu.analog[0], "ANALOG.A0"),
        (mcu.analog[1], "ANALOG.A1"),
        (mcu.analog[2], "ANALOG.A2"),
        (mcu.analog[3], "ANALOG.A3"),
        (mcu.analog[4], "ANALOG.A4"),
        (mcu.analog[5], "ANALOG.A5"),
        (mcu.digital.d5, "DIG.D5"),
        (mcu.digital.d6, "DIG.D6"),
        (mcu.digital.d9, "DIG.D9"),
        (mcu.digital.d10, "DIG.D10"),
        (mcu.digital.d11, "DIG.D11"),
        (mcu.digital.d12, "DIG.D12"),
        (mcu.digital.d13, "DIG.D13"),
        (pmic.enable, "ENABLE"),
        (pmic.ship_hold, "SHPHLD"),
    ] {
        board.label(node, NetLabel::local(name));
    }
    // For the layout: `differences.md` has the width and the gap of the original.
    for data in [usb.dp, usb.dm] {
        board.net_class(data, "USB_DIFF");
    }
    board
}
