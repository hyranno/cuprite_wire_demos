//! The RoyalBlue54L Feather of Lord's Boards, rewritten with cuprite_wire. An unofficial rewrite:
//! see `NOTICE`.

pub mod debugger;
pub mod mcu;
pub mod parts;
pub mod pmic;
pub mod usb;

use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    naming::NetLabel,
};

use debugger::Debugger;
use mcu::Mcu;
use pmic::Pmic;
use usb::Usb;

/// The board. All sheets of the original but `Connectors` are written so far.
pub fn board() -> CircuitBuilder {
    let mut board = CircuitBuilder::new();
    let usb = board.instantiate_subcircuit(Named("usb", Usb));
    let pmic = board.instantiate_subcircuit(Named("pmic", Pmic));
    let debugger = board.instantiate_subcircuit(Named("debugger", Debugger));
    let mcu = board.instantiate_subcircuit(Named("mcu", Mcu));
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
    ] {
        board.connect(a, b);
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
