//! ERC of each block alone and of the board.

use cuprite_wire::{
    erc::{ErcReport, ErcSettings, check_subcircuit},
    netlist::DenyOptions,
    parts::PinType,
};
use linear_lab_psu::{
    board,
    connectors::Knob,
    current_loop::{CurrentLoop, CurrentLoopPorts},
    output::{Output, OutputPorts},
    reference::{Reference, ReferencePorts},
    supply::{Supply, SupplyPorts},
    voltage_loop::{VoltageLoop, VoltageLoopPorts},
};

/// Fails if there is a violation, or an allowance that is not needed any more.
fn assert_clean(report: &ErcReport) {
    report.assert_clean();
    report.assert_allowances_used();
}

#[test]
fn supply() {
    let ports = SupplyPorts {
        ac1: Some(PinType::Passive),
        ac2: Some(PinType::Passive),
        bus: Some(PinType::PowerIn),
        negative: Some(PinType::PowerIn),
        gnd: Some(PinType::Passive),
    };
    let report = check_subcircuit(&Supply, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn reference() {
    let ports = ReferencePorts {
        bus: Some(PinType::PowerOut),
        out_neg: Some(PinType::PowerOut),
        vref: Some(PinType::Passive),
    };
    let report = check_subcircuit(&Reference, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn current_loop() {
    let ports = CurrentLoopPorts {
        bus: Some(PinType::PowerOut),
        negative: Some(PinType::PowerOut),
        gnd: Some(PinType::PowerOut),
        out_neg: Some(PinType::Passive),
        vref: Some(PinType::Output),
        knob: Knob {
            top: Some(PinType::Passive),
            wiper: Some(PinType::Passive),
            bottom: Some(PinType::Passive),
        },
        setpoint: Some(PinType::Input),
    };
    let report = check_subcircuit(&CurrentLoop, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn voltage_loop() {
    let ports = VoltageLoopPorts {
        bus: Some(PinType::PowerOut),
        negative: Some(PinType::PowerOut),
        out_pos: Some(PinType::Passive),
        out_neg: Some(PinType::Passive),
        knob: Some(PinType::Passive),
        setpoint: Some(PinType::Passive),
        drive: Some(PinType::Passive),
    };
    let report = check_subcircuit(&VoltageLoop, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn output() {
    let ports = OutputPorts {
        bus: Some(PinType::PowerOut),
        negative: Some(PinType::PowerOut),
        gnd: Some(PinType::PowerOut),
        drive: Some(PinType::Output),
        out_pos: Some(PinType::Passive),
        out_neg: Some(PinType::PowerIn),
    };
    let report = check_subcircuit(&Output, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn whole_board() {
    let netlist = board().to_netlist().unwrap();
    let netlist = netlist.deny_warnings(&DenyOptions::default()).unwrap();
    assert_clean(&netlist.erc(&ErcSettings::default()));
}
