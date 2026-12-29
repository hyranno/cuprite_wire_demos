//! The three boards connected: what ERC says about the right cable and about wrong ones, and that connecting the
//! boards does not change them.

use cuprite_wire::erc::{ErcSettings, ErcViolationKind};
use reflow_hot_plate::{boards, hot_plate, panel_cable};

/// The original has other names for the I²C bus of the display on the two boards. They are not allowed with
/// `erc_allow`: it allows any two names, so ERC would not find SCL and SDA swapped.
const I2C_NAMES: [&str; 2] = [
    "/control_board/LCD_SCL = /front_panel/SCL",
    "/control_board/LCD_SDA = /front_panel/SDA",
];

/// What ERC finds with this cable: the names of a net that differ, and the contacts that are not connected.
fn violations(cable: impl IntoIterator<Item = (usize, usize)>) -> Vec<String> {
    let netlist = hot_plate(cable).to_netlist().unwrap();
    let report = netlist.erc(&ErcSettings::default());
    let unused = &report.unused_allowances;
    assert!(unused.is_empty(), "{unused:#?}");
    let mut violations: Vec<_> = (report.violations.iter())
        .map(|violation| match violation.kind() {
            ErcViolationKind::BoardNetNamesDiffer { names, .. } => names.join(" = "),
            ErcViolationKind::BoardPortNotConnected { board, ports, .. } => {
                format!("{board} {} open", ports.join(", "))
            }
            other => other.to_string(),
        })
        .collect();
    violations.sort();
    violations
}

/// The cable with the contacts `a` and `b` of the control board swapped.
fn swapped(a: usize, b: usize) -> impl Iterator<Item = (usize, usize)> {
    panel_cable().map(move |(control, panel)| match control {
        _ if control == a => (b, panel),
        _ if control == b => (a, panel),
        _ => (control, panel),
    })
}

#[test]
fn right_cable() {
    assert_eq!(violations(panel_cable()), I2C_NAMES);
}

/// A cable that connects the same numbers puts the 3.3 V on GND.
#[test]
fn straight_cable() {
    let violations = violations((1..=10).map(|contact| (contact, contact)));
    for expected in [
        "control_board:+3.3V = front_panel:GND",
        "control_board:GND = front_panel:+3.3V",
    ] {
        assert!(violations.iter().any(|v| v == expected), "{violations:#?}");
    }
}

#[test]
fn swapped_buttons() {
    let expected = [
        I2C_NAMES[0],
        I2C_NAMES[1],
        "/control_board/panel/DOWN = /front_panel/UP",
        "/control_board/panel/UP = /front_panel/DOWN",
    ];
    assert_eq!(violations(swapped(8, 9)), expected);
}

#[test]
fn swapped_i2c() {
    let expected = [
        "/control_board/LCD_SCL = /front_panel/SDA",
        "/control_board/LCD_SDA = /front_panel/SCL",
    ];
    assert_eq!(violations(swapped(2, 4)), expected);
}

/// The interface counts from 0: `panel.5` is contact 6.
#[test]
fn broken_wire() {
    let expected = [
        I2C_NAMES[0],
        I2C_NAMES[1],
        "control_board panel.5 open",
        "front_panel 4 open",
    ];
    let cable = panel_cable().filter(|&(control, _)| control != 6);
    assert_eq!(violations(cable), expected);
}

/// GND has two wires, so ERC finds only that both are missing.
#[test]
fn broken_ground() {
    let without = |contacts: &'static [usize]| {
        panel_cable().filter(move |(control, _)| !contacts.contains(control))
    };
    assert_eq!(violations(without(&[1])), I2C_NAMES);
    let expected = [
        I2C_NAMES[0],
        I2C_NAMES[1],
        "control_board panel.0, panel.2 open",
        "front_panel 7, 9 open",
    ];
    assert_eq!(violations(without(&[1, 3])), expected);
}

/// The boards in the hot plate are those that are compared with the original, but for the heater.
#[test]
fn boards_are_the_same() {
    let hot_plate = hot_plate(panel_cable());
    let warnings = hot_plate.to_netlist().unwrap().warnings;
    assert!(warnings.is_empty(), "{warnings:#?}");

    let connected = hot_plate.boards();
    assert_eq!(connected.len(), 3);
    for (board, (name, alone)) in connected.iter().zip(boards()) {
        assert_eq!(board.name(), name);
        let board = board.circuit().to_netlist().unwrap().snapshot();
        let alone = alone.to_netlist().unwrap().snapshot();
        assert_eq!(board.components, alone.components, "{name}");
        if name == "heatbed" {
            // Its two pads are one net only where the heater is a wire.
            assert_eq!((board.nets.len(), alone.nets.len()), (2, 1));
        } else {
            assert_eq!(board, alone, "{name}");
        }
    }
}
