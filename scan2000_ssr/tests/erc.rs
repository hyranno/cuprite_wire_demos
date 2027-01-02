//! ERC of each block alone, with what the board connects to it, and of the board.

use cuprite_wire::{
    erc::{ErcReport, ErcSettings, check_subcircuit},
    netlist::DenyOptions,
    parts::PinType::{
        self, Bidirectional, Input, OpenCollector, Output, Passive, PowerIn, PowerOut, TriState,
    },
    subcircuit::{Interface, InterfaceWith, SubcircuitGenerator},
};
use scan2000_ssr::{
    board,
    fpga::{Fpga, FpgaPorts, Memory, MemoryPorts},
    relays::{Bank, BankPorts, BusPorts, Buses, Side, Switch, SwitchPorts},
    signals::{Commands, Configuration, Controls, Pair},
    slot::{BufferPorts, Buffers, Slot, SlotPorts},
    supply::{Supply, SupplyPorts},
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

fn commands(pin: PinType) -> Commands<Option<PinType>> {
    Commands::from_fn(|_| Some(pin))
}

fn wires() -> Pair<Option<PinType>> {
    Pair::from_fn(|_| Some(Passive))
}

#[test]
fn whole_board() {
    let netlist = board().to_netlist().unwrap();
    let netlist = netlist.deny_warnings(&DenyOptions::default()).unwrap();
    assert_clean(&netlist.erc(&ErcSettings::default()));
}

#[test]
fn slot() {
    let ports = SlotPorts {
        v5: Some(PowerIn),
        gnd: Some(PowerIn),
        commands: commands(Passive),
        id: Some(Passive),
        reset_n: Some(Passive),
    };
    check(&Slot, &ports);
}

#[test]
fn buffers() {
    let ports = BufferPorts {
        v5: Some(PowerOut),
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        commands: commands(Output),
        reset_n: Some(Output),
        buffered: commands(Bidirectional),
        creset_n: Some(Input),
    };
    check(&Buffers, &ports);
}

#[test]
fn supply() {
    let ports = SupplyPorts {
        v5: Some(PowerOut),
        gnd: Some(PowerOut),
        v3v3: Some(PowerIn),
        v1v2: Some(PowerIn),
    };
    check(&Supply, &ports);
}

#[test]
fn fpga() {
    let ports = FpgaPorts {
        v3v3: Some(PowerOut),
        v1v2: Some(PowerOut),
        gnd: Some(PowerOut),
        commands: commands(TriState),
        controls: Controls::from_fn(|_| Some(Passive)),
        configuration: Configuration {
            sck: Some(Input),
            sdi: Some(Bidirectional),
            sdo: Some(Bidirectional),
            cs_n: Some(Input),
            creset_n: Some(Passive),
            cdone: Some(Passive),
        },
    };
    check(&Fpga, &ports);
}

#[test]
fn memory() {
    let ports = MemoryPorts {
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        configuration: Configuration {
            sck: Some(Bidirectional),
            sdi: Some(Bidirectional),
            sdo: Some(Bidirectional),
            cs_n: Some(Bidirectional),
            creset_n: Some(Input),
            cdone: Some(OpenCollector),
        },
    };
    check(&Memory, &ports);
}

#[test]
fn switch() {
    let ports = SwitchPorts {
        control: Some(Output),
        gnd: Some(PowerOut),
        a: wires(),
        b: wires(),
    };
    check(&Switch, &ports);
}

#[test]
fn banks() {
    for side in [Side::Input, Side::Sense] {
        let ports = BankPorts {
            controls: [Some(Output); 10],
            gnd: Some(PowerOut),
            inputs: std::array::from_fn(|_| wires()),
            bus: wires(),
        };
        check(&Bank { side }, &ports);
    }
}

#[test]
fn buses() {
    let ports = BusPorts {
        bus2_input: Some(Output),
        bus2_sense: Some(Output),
        gnd: Some(PowerOut),
        input: wires(),
        bus2: wires(),
        sense: wires(),
    };
    check(&Buses, &ports);
}
