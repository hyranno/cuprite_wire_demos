//! ERC of each block alone.
//!
//! The violations that the original has too are listed one by one. `erc_allow` would silence the rule
//! on the whole net, here GND, and hide any other output shorted to it.

use cuprite_wire::{
    erc::{ErcPin, ErcReport, ErcSettings, ErcViolationKind, check_subcircuit},
    parts::PinType,
};
use royalblue54l_feather::pmic::{Pmic, PmicPorts};

/// Fails unless the violations are exactly these conflicts of 2 pins, in any order.
fn assert_only_conflicts(report: &ErcReport, expected: &[[&str; 2]]) {
    let name = |pin: &ErcPin| match pin {
        ErcPin::Part { pin_id, .. } => pin_id.clone(),
        ErcPin::Virtual { name, .. } => name.clone(),
        other => panic!("unknown kind of pin: {other:?}"),
    };
    let mut found: Vec<[String; 2]> = Vec::new();
    for violation in &report.violations {
        match violation.kind() {
            ErcViolationKind::PinToPin { pin, other, .. } => found.push([name(pin), name(other)]),
            _ => panic!("unexpected violation:\n{report}"),
        }
    }
    found.sort();
    let mut expected: Vec<_> = expected.iter().map(|pins| pins.map(String::from)).collect();
    expected.sort();
    assert_eq!(found, expected, "{report}");
}

#[test]
fn pmic() {
    let ports = PmicPorts {
        usb_vbus: Some(PinType::PowerOut),
        usb_cc1: Some(PinType::Bidirectional),
        usb_cc2: Some(PinType::Bidirectional),
        battery: Some(PinType::PowerOut),
        gnd: Some(PinType::PowerOut),
        vbus_out: Some(PinType::PowerIn),
        vsys: Some(PinType::PowerIn),
        vdd: Some(PinType::PowerIn),
        sda: Some(PinType::Bidirectional),
        scl: Some(PinType::Bidirectional),
        interrupt: Some(PinType::Bidirectional),
        enable: Some(PinType::Passive),
        ship_hold: Some(PinType::Passive),
    };
    let report = check_subcircuit(&Pmic, &(), &ports, &ErcSettings::default()).unwrap();
    // KiCad reports the first two for the original when `pin_to_pin` is turned on, which the project
    // of the original sets to "ignore". They are the pins of the unused buck 1 and load switches,
    // wired as in the original; not checked against the datasheet.
    // The third is the second again, seen from the port `gnd` of this test.
    assert_only_conflicts(
        &report,
        &[
            ["vout1", "vsys"],
            ["lsout1", "lsout2"],
            ["lsout2", "port gnd"],
        ],
    );
}
