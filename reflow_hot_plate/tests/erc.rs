//! ERC of each board alone, with what the others connect to it.

use cuprite_wire::{
    erc::{ErcReport, ErcSettings, check_subcircuit},
    parts::PinType::{Bidirectional, Input, Output, Passive, PowerOut},
};
use reflow_hot_plate::{front_panel::FrontPanel, heatbed::Heatbed};

/// Fails if there is a violation, or an allowance that is not needed any more.
fn assert_clean(report: &ErcReport) {
    report.assert_clean();
    let unused = &report.unused_allowances;
    assert!(unused.is_empty(), "{unused:#?}");
}

#[test]
fn front_panel() {
    let contacts = [
        PowerOut,      // +3.3V
        Input,         // DOWN
        Input,         // UP
        Input,         // RIGHT
        Input,         // LEFT
        Output,        // STATUS
        Output,        // SCL
        PowerOut,      // GND
        Bidirectional, // SDA
        Passive,       // the second GND
    ];
    let contacts = contacts.map(Some);
    let report = check_subcircuit(&FrontPanel, &(), &contacts, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn heatbed() {
    let wires = [Some(Passive); 2];
    let report = check_subcircuit(&Heatbed, &(), &wires, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}
