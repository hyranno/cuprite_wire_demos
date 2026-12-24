//! ERC of each block alone.
//!
//! The violations that the original has too are listed one by one. `erc_allow` would silence the rule
//! on the whole net, here GND, and hide any other output shorted to it.

use cuprite_wire::{
    erc::{ErcPin, ErcReport, ErcSettings, ErcViolationKind, Severity, check_subcircuit},
    parts::PinType,
    subcircuit::Interface,
};
use royalblue54l_feather::{
    board,
    connectors::{Battery, BatteryPorts, HeaderPorts, Headers, Qwiic, QwiicPorts},
    debugger::{Debugger, DebuggerPorts, LevelShifter, LevelShifterPorts},
    mcu::{Flash, FlashPorts, Mcu, McuPorts},
    pmic::{Pmic, PmicPorts},
    usb::{Usb, UsbPorts},
};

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

#[test]
fn usb() {
    let ports = UsbPorts {
        vbus: Some(PinType::PowerIn),
        gnd: Some(PinType::PowerOut),
        cc1: Some(PinType::Bidirectional),
        cc2: Some(PinType::Bidirectional),
        dp: Some(PinType::Bidirectional),
        dm: Some(PinType::Bidirectional),
    };
    let report = check_subcircuit(&Usb, &(), &ports, &ErcSettings::default()).unwrap();
    report.assert_clean();
}

/// The unused channel 1 of the level shifter, on GND as in the original. A `PowerOut` pin, as the port
/// `gnd` has to be here, warns with a bidirectional pin; GND of the original has none.
const GROUNDED_CHANNEL: [[&str; 2]; 2] = [["a1", "port gnd"], ["b1", "port gnd"]];

#[test]
fn level_shifter() {
    let names = LevelShifterPorts::<Option<PinType>>::names();
    let ports = LevelShifterPorts::from_fn(|index| match names[index].as_str() {
        "gnd" | "vcc_a" | "vcc_b" => Some(PinType::PowerOut),
        _ => Some(PinType::Bidirectional),
    });
    let report = check_subcircuit(&LevelShifter, &(), &ports, &ErcSettings::default()).unwrap();
    assert_only_conflicts(&report, &GROUNDED_CHANNEL);
}

/// The symbol of the nRF52833 has the type `unspecified` for all pins but one, which warns with every pin
/// it is connected to. Those warnings are turned off; conflicts between the other parts are still found.
fn without_unspecified() -> ErcSettings {
    let mut settings = ErcSettings::default();
    for other in PinType::ALL {
        if other != PinType::NoConnect {
            settings
                .pin_map
                .set(PinType::Unspecified, other, Severity::Ignore);
        }
    }
    settings
}

#[test]
fn debugger() {
    let names = DebuggerPorts::<Option<PinType>>::names();
    let ports = DebuggerPorts::from_fn(|index| match names[index].as_str() {
        "gnd" | "vbus" | "target_vdd" => Some(PinType::PowerOut),
        _ => Some(PinType::Bidirectional),
    });
    let report = check_subcircuit(&Debugger, &(), &ports, &without_unspecified()).unwrap();
    assert_only_conflicts(&report, &GROUNDED_CHANNEL);
}

#[test]
fn mcu() {
    let names = McuPorts::<Option<PinType>>::names();
    let ports = McuPorts::from_fn(|index| match names[index].as_str() {
        "gnd" | "vdd" => Some(PinType::PowerOut),
        _ => Some(PinType::Bidirectional),
    });
    let report = check_subcircuit(&Mcu, &(), &ports, &ErcSettings::default()).unwrap();
    report.assert_clean();
}

#[test]
fn flash() {
    let names = FlashPorts::<Option<PinType>>::names();
    let ports = FlashPorts::from_fn(|index| match names[index].as_str() {
        "gnd" | "vdd" => Some(PinType::PowerOut),
        "cs" | "clk" => Some(PinType::Output),
        _ => Some(PinType::Bidirectional),
    });
    let report = check_subcircuit(&Flash, &(), &ports, &ErcSettings::default()).unwrap();
    report.assert_clean();
}

#[test]
fn headers() {
    let names = HeaderPorts::<Option<PinType>>::names();
    let ports = HeaderPorts::from_fn(|index| match names[index].as_str() {
        "gnd" | "vdd" | "vsys" => Some(PinType::PowerOut),
        _ => Some(PinType::Bidirectional),
    });
    let report = check_subcircuit(&Headers, &(), &ports, &ErcSettings::default()).unwrap();
    report.assert_clean();
}

#[test]
fn battery() {
    let ports = BatteryPorts {
        positive: Some(PinType::PowerIn),
        gnd: Some(PinType::PowerOut),
    };
    let report = check_subcircuit(&Battery, &(), &ports, &ErcSettings::default()).unwrap();
    report.assert_clean();
}

#[test]
fn qwiic() {
    let ports = QwiicPorts {
        gnd: Some(PinType::PowerOut),
        vdd: Some(PinType::PowerOut),
        sda: Some(PinType::Bidirectional),
        scl: Some(PinType::Bidirectional),
    };
    let report = check_subcircuit(&Qwiic, &(), &ports, &ErcSettings::default()).unwrap();
    report.assert_clean();
}

/// Nothing but the conflicts of the blocks, with the `power_flag` on GND in place of the port `gnd`.
#[test]
fn whole_board() {
    let netlist = board().build(&()).to_netlist().unwrap();
    let report = netlist.erc(&without_unspecified());
    assert_only_conflicts(
        &report,
        &[
            ["vout1", "vsys"],
            ["lsout1", "lsout2"],
            ["lsout2", "PWR_FLAG"],
            ["a1", "PWR_FLAG"],
            ["b1", "PWR_FLAG"],
        ],
    );
}
