//! ERC of each block alone.
//!
//! The conflicts that the original has too are allowed in the code of the blocks, for the pins one by one
//! (`erc_allow_pin`), so any other output shorted to GND is still found.

use cuprite_wire::{
    erc::{ErcReport, ErcSettings, check_subcircuit},
    netlist::DenyOptions,
    parts::PinType,
    subcircuit::Interface,
};
use royalblue54l_feather::{
    board,
    connectors::{Battery, BatteryPorts, HeaderPorts, Headers, Qwiic, QwiicPorts},
    debugger::{Debugger, DebuggerPorts, LevelShifter, LevelShifterPorts},
    mcu::{Flash, FlashPorts, Mcu, McuPorts},
    pmic::{Pmic, PmicPorts},
    signals::I2cPorts,
    usb::{Usb, UsbPorts},
};

const I2C: I2cPorts<Option<PinType>> = I2cPorts {
    sda: Some(PinType::Bidirectional),
    scl: Some(PinType::Bidirectional),
};

/// Fails if there is a violation, or an allowance that is not needed any more.
fn assert_clean(report: &ErcReport) {
    report.assert_clean();
    report.assert_allowances_used();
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
        i2c: I2C,
        interrupt: Some(PinType::Bidirectional),
        enable: Some(PinType::Passive),
        ship_hold: Some(PinType::Passive),
    };
    let report = check_subcircuit(&Pmic, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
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
    assert_clean(&report);
}

#[test]
fn level_shifter() {
    let names = LevelShifterPorts::<Option<PinType>>::names();
    let ports = LevelShifterPorts::from_fn(|index| match names[index].as_str() {
        "gnd" | "vcc_a" | "vcc_b" => Some(PinType::PowerOut),
        _ => Some(PinType::Bidirectional),
    });
    let report = check_subcircuit(&LevelShifter, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn debugger() {
    let names = DebuggerPorts::<Option<PinType>>::names();
    let ports = DebuggerPorts::from_fn(|index| match names[index].as_str() {
        "gnd" | "vbus" | "target_vdd" => Some(PinType::PowerOut),
        _ => Some(PinType::Bidirectional),
    });
    let report = check_subcircuit(&Debugger, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn mcu() {
    let names = McuPorts::<Option<PinType>>::names();
    let ports = McuPorts::from_fn(|index| match names[index].as_str() {
        "gnd" | "vdd" => Some(PinType::PowerOut),
        _ => Some(PinType::Bidirectional),
    });
    let report = check_subcircuit(&Mcu, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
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
    assert_clean(&report);
}

#[test]
fn headers() {
    let names = HeaderPorts::<Option<PinType>>::names();
    let ports = HeaderPorts::from_fn(|index| match names[index].as_str() {
        "gnd" | "vdd" | "vsys" => Some(PinType::PowerOut),
        _ => Some(PinType::Bidirectional),
    });
    let report = check_subcircuit(&Headers, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn battery() {
    let ports = BatteryPorts {
        positive: Some(PinType::PowerIn),
        gnd: Some(PinType::PowerOut),
    };
    let report = check_subcircuit(&Battery, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn qwiic() {
    let ports = QwiicPorts {
        gnd: Some(PinType::PowerOut),
        vdd: Some(PinType::PowerOut),
        i2c: I2C,
    };
    let report = check_subcircuit(&Qwiic, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn whole_board() {
    let netlist = board().to_netlist().unwrap();
    let netlist = netlist.deny_warnings(&DenyOptions::default()).unwrap();
    let report = netlist.erc(&ErcSettings::default());
    assert_clean(&report);
}
