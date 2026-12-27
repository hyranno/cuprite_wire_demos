//! The RoyalBlue54L Feather of Lord's Boards, rewritten with cuprite_wire. An unofficial rewrite:
//! see `NOTICE`.

pub mod connectors;
pub mod debugger;
pub mod mcu;
pub mod parts;
pub mod pmic;
pub mod usb;

use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    naming::NetLabel,
    parts::PartExt,
    subcircuit::Interface,
};

use connectors::{Battery, Headers, Qwiic};
use debugger::Debugger;
use mcu::Mcu;
use parts::MountingHole;
use pmic::Pmic;
use usb::Usb;

/// The signals that go from the microcontroller to the headers, under the same name in both blocks.
const HEADER_SIGNALS: [&str; 21] = [
    "reset", "uart_rx", "uart_tx", "sck", "mosi", "miso", "sda", "scl", "a0", "a1", "a2", "a3",
    "a4", "a5", "d5", "d6", "d9", "d10", "d11", "d12", "d13",
];

/// The whole board, but for the logo of Lord's Boards.
pub fn board() -> CircuitBuilder {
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
        (mcu.uart_rx, debugger.uart_rx),
        (mcu.uart_tx, debugger.uart_tx),
        (mcu.reset, debugger.reset),
        (mcu.swdio, debugger.swdio),
        (mcu.swdclk, debugger.swdclk),
        (mcu.pmic_sda, pmic.sda),
        (mcu.pmic_scl, pmic.scl),
        (mcu.pmic_interrupt, pmic.interrupt),
        (battery.positive, pmic.battery),
        (battery.gnd, pmic.gnd),
        (qwiic.gnd, pmic.gnd),
        (qwiic.vdd, pmic.vdd),
        (qwiic.sda, mcu.sda),
        (qwiic.scl, mcu.scl),
        (headers.gnd, pmic.gnd),
        (headers.vdd, pmic.vdd),
        (headers.vsys, pmic.vsys),
        (headers.battery, pmic.battery),
        (headers.enable, pmic.enable),
        (headers.ship_hold, pmic.ship_hold),
    ] {
        board.connect(a, b);
    }
    for signal in HEADER_SIGNALS {
        let [a, b] = [mcu.value(signal), headers.value(signal)].map(|node| node.copied());
        board.connect(a.expect("a port of Mcu"), b.expect("a port of Headers"));
    }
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
        (debugger.uart_rx, "UART.RX"),
        (debugger.uart_tx, "UART.TX"),
        (debugger.reset, "SWD_TRG.RESET"),
        (debugger.swdio, "SWD_TRG.SWDIO"),
        (debugger.swdclk, "SWD_TRG.SWDCLK"),
        (pmic.sda, "NPM1300.SDA"),
        (pmic.scl, "NPM1300.SCL"),
        (pmic.interrupt, "NPM1300.INT"),
        (mcu.sda, "I2C.SDA"),
        (mcu.scl, "I2C.SCL"),
        (mcu.sck, "SPI.SCK"),
        (mcu.mosi, "SPI.MOSI"),
        (mcu.miso, "SPI.MISO"),
        (mcu.a0, "ANALOG.A0"),
        (mcu.a1, "ANALOG.A1"),
        (mcu.a2, "ANALOG.A2"),
        (mcu.a3, "ANALOG.A3"),
        (mcu.a4, "ANALOG.A4"),
        (mcu.a5, "ANALOG.A5"),
        (mcu.d5, "DIG.D5"),
        (mcu.d6, "DIG.D6"),
        (mcu.d9, "DIG.D9"),
        (mcu.d10, "DIG.D10"),
        (mcu.d11, "DIG.D11"),
        (mcu.d12, "DIG.D12"),
        (mcu.d13, "DIG.D13"),
        (pmic.enable, "ENABLE"),
        (pmic.ship_hold, "SHPHLD"),
    ] {
        board.label(node, NetLabel::local(name));
    }
    board
}
