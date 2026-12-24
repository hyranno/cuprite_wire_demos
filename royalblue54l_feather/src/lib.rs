//! The RoyalBlue54L Feather of Lord's Boards, rewritten with cuprite_wire. An unofficial rewrite:
//! see `NOTICE`.

pub mod debugger;
pub mod parts;
pub mod pmic;
pub mod usb;

use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    naming::NetLabel,
};

use debugger::Debugger;
use pmic::Pmic;
use usb::Usb;

/// The board. The sheets `nPM1300` and `Debugger` of the original are written so far.
pub fn board() -> CircuitBuilder {
    let mut board = CircuitBuilder::new();
    let usb = board.instantiate_subcircuit(Named("usb", Usb));
    let pmic = board.instantiate_subcircuit(Named("pmic", Pmic));
    let debugger = board.instantiate_subcircuit(Named("debugger", Debugger));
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
        (pmic.enable, "ENABLE"),
        (pmic.ship_hold, "SHPHLD"),
    ] {
        board.label(node, NetLabel::local(name));
    }
    board
}
