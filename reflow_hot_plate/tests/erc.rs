//! ERC of each board alone, with what the others connect to it, and of each block of the control board.

use cuprite_wire::{
    erc::{ErcReport, ErcSettings, check_subcircuit},
    parts::PinType::{self, Bidirectional, Input, Output, Passive, PowerIn, PowerOut},
    subcircuit::{Interface, SubcircuitGenerator},
};
use reflow_hot_plate::{
    control_board::{
        ControlBoard, ControlBoardPorts,
        connectors::{Aux, AuxPorts, Panel, PanelPorts},
        heater_driver::{HeaterDriver, HeaterDriverPorts},
        indicators::{IndicatorPorts, Indicators},
        mcu::{Mcu, McuPorts},
        power_supply::{PowerSupply, PowerSupplyPorts},
        temperature::{Pt100, Pt100Ports, Thermocouple, ThermocouplePorts},
        usb::{Usb, UsbPorts},
    },
    front_panel::FrontPanel,
    heatbed::{Heatbed, Trace},
    signals::{AuxSignals, PanelSignals, StageLeds, ThermocoupleBus, UsbData},
};

/// Fails if there is a violation, or an allowance that is not needed any more.
fn assert_clean(report: &ErcReport) {
    report.assert_clean();
    let unused = &report.unused_allowances;
    assert!(unused.is_empty(), "{unused:#?}");
}

/// The pins that the circuit around a block has at its interface.
type Around<G> = <<G as SubcircuitGenerator>::Interface as Interface>::With<Option<PinType>>;

fn check<G: SubcircuitGenerator<Options = ()>>(block: &G, ports: &Around<G>) {
    assert_clean(&check_subcircuit(block, &(), ports, &ErcSettings::default()).unwrap());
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
    let heatbed = Heatbed { trace: Trace::Wire };
    let wires = [Some(Passive); 2];
    let report = check_subcircuit(&heatbed, &(), &wires, &ErcSettings::default()).unwrap();
    assert_clean(&report);
}

#[test]
fn control_board() {
    let ports = ControlBoardPorts {
        // From contact 1: GND, SDA, GND, SCL, the status LED, the buttons and 3.3 V.
        panel: [
            Passive,
            Bidirectional,
            Passive,
            Input,
            Passive,
            Passive,
            Passive,
            Passive,
            Passive,
            PowerIn,
        ]
        .map(Some),
        heater: [Some(Passive); 2],
    };
    check(&ControlBoard, &ports);
}

#[test]
fn power_supply() {
    let ports = PowerSupplyPorts {
        v24: Some(Passive),
        v5: Some(Passive),
        v3v3: Some(PowerIn),
        gnd: Some(PowerIn),
    };
    check(&PowerSupply, &ports);
}

#[test]
fn mcu() {
    let ports = McuPorts {
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        vdd: Some(Passive),
        panel: PanelSignals {
            down: Some(Passive),
            up: Some(Passive),
            right: Some(Passive),
            left: Some(Passive),
            status: Some(Passive),
            scl: Some(Input),
            sda: Some(Bidirectional),
        },
        aux: AuxSignals {
            scl: Some(Passive),
            sda: Some(Passive),
            cs: Some(Passive),
            sck: Some(Passive),
            miso: Some(Passive),
            mosi: Some(Passive),
        },
        leds: StageLeds {
            preheat: Some(Passive),
            soak: Some(Passive),
            reflow: Some(Passive),
            cooling: Some(Passive),
        },
        buzzer: Some(Passive),
        usb: UsbData {
            dp: Some(Bidirectional),
            dm: Some(Bidirectional),
        },
        thermocouple: ThermocoupleBus {
            sck: Some(Input),
            cs: Some(Input),
            so: Some(Output),
        },
        pt100: Some(Output),
        heater: Some(Passive),
    };
    check(&Mcu, &ports);
}

#[test]
fn panel() {
    let mut contacts = [Some(Passive); 10];
    contacts[1] = Some(Bidirectional); // SDA
    contacts[3] = Some(Input); // SCL
    let ports = PanelPorts {
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        signals: PanelSignals {
            down: Some(Input),
            up: Some(Input),
            right: Some(Input),
            left: Some(Input),
            status: Some(Output),
            scl: Some(Output),
            sda: Some(Bidirectional),
        },
        contacts,
    };
    check(&Panel, &ports);
}

#[test]
fn aux() {
    let ports = AuxPorts {
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        signals: AuxSignals {
            scl: Some(Output),
            sda: Some(Bidirectional),
            cs: Some(Output),
            sck: Some(Output),
            miso: Some(Input),
            mosi: Some(Output),
        },
    };
    check(&Aux, &ports);
}

#[test]
fn indicators() {
    let ports = IndicatorPorts {
        v24: Some(PowerOut),
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        stages: StageLeds {
            preheat: Some(Output),
            soak: Some(Output),
            reflow: Some(Output),
            cooling: Some(Output),
        },
        buzzer: Some(Output),
    };
    check(&Indicators, &ports);
}

#[test]
fn usb() {
    let ports = UsbPorts {
        v5: Some(Passive),
        gnd: Some(PowerOut),
        vdd: Some(PowerOut),
        data: UsbData {
            dp: Some(Bidirectional),
            dm: Some(Bidirectional),
        },
    };
    check(&Usb, &ports);
}

#[test]
fn pt100() {
    let ports = Pt100Ports {
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        wires: [Some(Passive); 3],
        out: Some(Input),
    };
    check(&Pt100, &ports);
}

#[test]
fn thermocouple() {
    let ports = ThermocouplePorts {
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        wires: [Some(Passive); 2],
        bus: ThermocoupleBus {
            sck: Some(Output),
            cs: Some(Output),
            so: Some(Input),
        },
    };
    check(&Thermocouple, &ports);
}

#[test]
fn heater_driver() {
    let ports = HeaterDriverPorts {
        v24: Some(PowerOut),
        gnd: Some(PowerOut),
        control: Some(Output),
        heater: [Some(Passive); 2],
    };
    check(&HeaterDriver, &ports);
}
