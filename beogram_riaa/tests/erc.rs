//! ERC of each block alone and of the board.

use beogram_riaa::{
    board,
    channel::{Channel, ChannelPorts, Pickup},
    mute::{Mute, MutePorts},
    supply::{Supply, SupplyPorts},
};
use cuprite_wire::{
    erc::{ErcReport, ErcSettings, check_subcircuit},
    netlist::DenyOptions,
    parts::PinType,
};

/// Fails if there is a violation, or an allowance that is not needed any more.
fn assert_clean(report: &ErcReport) {
    report.assert_clean();
    report.assert_allowances_used();
}

#[test]
fn supply() {
    let ports = SupplyPorts {
        unregulated: Some(PinType::PowerOut),
        gnd: Some(PinType::PowerOut),
        regulated: Some(PinType::PowerIn),
    };
    let report = check_subcircuit(&Supply, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn channel() {
    let ports = ChannelPorts {
        supply: Some(PinType::PowerOut),
        gnd: Some(PinType::PowerOut),
        pickup: Pickup {
            signal: Some(PinType::Passive),
            ret: Some(PinType::Passive),
        },
        output: Some(PinType::Input),
    };
    let report = check_subcircuit(&Channel, &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn mute() {
    let ports = MutePorts {
        supply: Some(PinType::PowerOut),
        gnd: Some(PinType::PowerOut),
        relay_on: Some(PinType::Output),
        left: Some(PinType::Passive),
        right: Some(PinType::Passive),
    };
    let report = check_subcircuit(&Mute::default(), &(), &ports, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn whole_board() {
    let netlist = board().to_netlist().unwrap();
    let netlist = netlist.deny_warnings(&DenyOptions::default()).unwrap();
    assert_clean(&netlist.erc(&ErcSettings::default()));
}
