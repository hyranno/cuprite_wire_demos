//! ERC of each block alone, with what the board connects to it, and of the board.

use b_parasite::{
    board,
    climate::{ClimatePorts, ClimateSensor},
    light::{LightPorts, LightSensor},
    mcu::{Mcu, McuPorts},
    signals::{I2c, Light, Soil},
    soil::{SoilPorts, SoilSensor},
};
use cuprite_wire::{
    erc::{ErcReport, ErcSettings, check_subcircuit},
    netlist::DenyOptions,
    parts::PinType::{self, Bidirectional, Input, Passive, PowerOut},
    subcircuit::{Interface, InterfaceWith, SubcircuitGenerator},
};

/// Fails if there is a violation, or an allowance that is not needed any more.
fn assert_clean(report: &ErcReport) {
    report.assert_clean();
    report.assert_allowances_used();
}

/// `ports` are the pins that the circuit around the block has at its interface.
fn check<G: SubcircuitGenerator<Options = ()>>(
    block: &G,
    ports: &InterfaceWith<G, Option<PinType>>,
) {
    assert_clean(&check_subcircuit(block, &(), ports, &ErcSettings::default()).unwrap());
}

#[test]
fn whole_board() {
    let netlist = board().to_netlist().unwrap();
    let netlist = netlist.deny_warnings(&DenyOptions::default()).unwrap();
    assert_clean(&netlist.erc(&ErcSettings::default()));
}

#[test]
fn mcu() {
    let ports = McuPorts {
        v3: Some(PowerOut),
        gnd: Some(PowerOut),
        soil: Soil::from_fn(|_| Some(Passive)),
        light: Light::from_fn(|_| Some(Passive)),
        i2c: I2c {
            scl: Some(Input),
            sda: Some(Bidirectional),
        },
    };
    check(&Mcu, &ports);
}

#[test]
fn soil() {
    let ports = SoilPorts {
        gnd: Some(PowerOut),
        signals: Soil::from_fn(|_| Some(Bidirectional)),
        electrode: None,
    };
    check(&SoilSensor, &ports);
}

#[test]
fn climate() {
    let ports = ClimatePorts {
        v3: Some(PowerOut),
        gnd: Some(PowerOut),
        i2c: I2c::from_fn(|_| Some(Bidirectional)),
    };
    check(&ClimateSensor, &ports);
}

#[test]
fn light() {
    let ports = LightPorts {
        gnd: Some(PowerOut),
        signals: Light::from_fn(|_| Some(Bidirectional)),
    };
    check(&LightSensor, &ports);
}
