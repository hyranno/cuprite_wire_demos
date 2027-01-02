//! ERC of each block alone, with what the board connects to it, and of the board.

use cuprite_wire::{
    circuit::{CircuitBuilder, SharedPart},
    erc::{ErcReport, ErcSettings, check_subcircuit},
    netlist::DenyOptions,
    parts::PinType::{self, Input, Output, Passive, PowerIn, PowerOut},
    subcircuit::{Interface, InterfaceWith, SubcircuitGenerator},
};
use shrike_analog::{
    adc::{AdcChannel, AdcPorts},
    board,
    dac::{DacChannel, DacPorts},
    digital::{DigitalInputs, DigitalOutputs, DigitalPorts, ModePorts, ModeSwitch},
    module::{Module, ModulePorts},
    parts::{Mcp6004, Tlv3202},
    signals::AdcLoop,
    supply::{AnalogSupply, SupplyPorts},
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

fn amplifiers() -> SharedPart {
    CircuitBuilder::<()>::new().shared_part(Mcp6004::new())
}

fn comparators() -> SharedPart {
    CircuitBuilder::<()>::new().shared_part(Tlv3202::new())
}

#[test]
fn whole_board() {
    let netlist = board().to_netlist().unwrap();
    let netlist = netlist.deny_warnings(&DenyOptions::default()).unwrap();
    assert_clean(&netlist.erc(&ErcSettings::default()));
}

#[test]
fn module() {
    let ports = ModulePorts {
        v3: Some(PowerIn),
        gnd: Some(PowerIn),
        inputs: [Some(Passive); 8],
        outputs: [Some(Passive); 8],
        modes: [Some(Passive); 2],
        dac_pulses: [Some(Passive); 2],
        adc_loops: [(); 2].map(|()| AdcLoop::from_fn(|_| Some(Passive))),
    };
    check(&Module, &ports);
}

#[test]
fn supply() {
    let block = AnalogSupply {
        amplifiers: amplifiers(),
        comparators: comparators(),
    };
    let ports = SupplyPorts {
        v3: Some(PowerOut),
        gnd: Some(PowerOut),
        v3_analog: None,
        vref: Some(Input),
    };
    check(&block, &ports);
}

#[test]
fn adc() {
    for (channel, buffer_unit, comparator_unit) in [(0, 2, 1), (1, 3, 2)] {
        let block = AdcChannel {
            channel,
            amplifiers: amplifiers(),
            buffer_unit,
            comparators: comparators(),
            comparator_unit,
        };
        let ports = AdcPorts {
            v3: Some(PowerOut),
            gnd: Some(PowerOut),
            vref: Some(Passive),
            input: Some(Passive),
            signals: AdcLoop {
                comparator: Some(Input),
                feedback: Some(Output),
            },
        };
        check(&block, &ports);
    }
}

#[test]
fn dac() {
    for (channel, buffer_unit) in [(0, 1), (1, 4)] {
        let block = DacChannel {
            channel,
            amplifiers: amplifiers(),
            buffer_unit,
        };
        let ports = DacPorts {
            gnd: Some(PowerOut),
            pulses: Some(Output),
            output: Some(Passive),
        };
        check(&block, &ports);
    }
}

#[test]
fn digital() {
    let ports = |inside| DigitalPorts {
        gnd: Some(PowerOut),
        outside: [Some(Passive); 8],
        inside: [Some(inside); 8],
    };
    check(&DigitalInputs, &ports(Input));
    check(&DigitalOutputs, &ports(Output));
}

#[test]
fn mode() {
    let ports = ModePorts {
        v3: Some(PowerOut),
        gnd: Some(PowerOut),
        modes: [Some(Input); 2],
    };
    check(&ModeSwitch, &ports);
}
