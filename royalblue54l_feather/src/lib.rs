//! The RoyalBlue54L Feather of Lord's Boards, rewritten with cuprite_wire. An unofficial rewrite:
//! see `NOTICE`.

pub mod parts;
pub mod pmic;

use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    naming::NetLabel,
};

use pmic::Pmic;

/// The board. Only the sheet `nPM1300` of the original is written so far.
pub fn board() -> CircuitBuilder {
    let mut board = CircuitBuilder::new();
    let pmic = board.instantiate_subcircuit(Named("pmic", Pmic));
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
        (pmic.usb_vbus, "USB.VBUS"),
        (pmic.usb_cc1, "USB.CC1"),
        (pmic.usb_cc2, "USB.CC2"),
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
