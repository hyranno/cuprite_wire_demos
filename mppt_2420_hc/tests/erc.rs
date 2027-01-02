//! ERC of each block alone, with what the board connects to it, and of the board.

use cuprite_wire::{
    erc::{ErcReport, ErcSettings, check_subcircuit},
    netlist::DenyOptions,
    parts::PinType::{self, Bidirectional, Input, Output, Passive, PowerIn, PowerOut},
    subcircuit::{InterfaceWith, SubcircuitGenerator},
};
use mppt_2420_hc::{
    board,
    can::{Can, CanPorts},
    connectors::{TerminalPorts, Terminals, Uext, UextPorts},
    dcdc::{
        BatteryFilter, BatteryFilterPorts, HalfBridge, HalfBridgePorts, SolarInput, SolarInputPorts,
    },
    load_switch::{LoadCurrent, LoadCurrentPorts, LoadSwitch, LoadSwitchPorts},
    mcu::{Flash, FlashPorts, Mcu, McuPorts, StatusLed, StatusLedPorts},
    measurement::{
        InductorCurrent, InductorCurrentPorts, Temperature, TemperaturePorts, Voltage, VoltagePorts,
    },
    signals::{CanSignals, HalfBridgePwm, I2c, Measurements, Spi, Uart, UextSignals},
    supply::{
        ChargePump, ChargePumpPorts, Selector, SelectorPorts, Supply3v3, Supply3v3Ports, Supply12v,
        Supply12vPorts,
    },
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

/// UART, I²C and SPI, as the side of the microcontroller or of the extension sees them.
fn uext_signals(output: PinType, input: PinType) -> UextSignals<Option<PinType>> {
    UextSignals {
        uart: Uart {
            tx: Some(output),
            rx: Some(input),
        },
        i2c: I2c {
            scl: Some(output),
            sda: Some(Bidirectional),
        },
        spi: Spi {
            sck: Some(output),
            miso: Some(input),
            mosi: Some(output),
            cs: Some(output),
        },
    }
}

#[test]
fn whole_board() {
    let netlist = board().to_netlist().unwrap();
    let netlist = netlist.deny_warnings(&DenyOptions::default()).unwrap();
    assert_clean(&netlist.erc(&ErcSettings::default()));
}

#[test]
fn terminals() {
    let ports = TerminalPorts {
        solar_pos: Some(Passive),
        solar_neg: Some(Passive),
        battery: Some(Passive),
        load: Some(Passive),
        gnd: Some(PowerIn),
        always_on: Some(Passive),
        peripheral_info: Some(Bidirectional),
    };
    check(&Terminals, &ports);
}

#[test]
fn uext() {
    let ports = UextPorts {
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        signals: uext_signals(Output, Input),
    };
    check(&Uext, &ports);
}

#[test]
fn half_bridge() {
    let ports = HalfBridgePorts {
        solar_pos: Some(Passive),
        v12: Some(PowerOut),
        gnd: Some(PowerOut),
        pwm: HalfBridgePwm {
            high: Some(Output),
            low: Some(Output),
        },
        low_drive: Some(Passive),
        inductor: Some(Passive),
    };
    check(&HalfBridge, &ports);
}

#[test]
fn solar_input() {
    let ports = SolarInputPorts {
        solar_pos: Some(Passive),
        solar_neg: Some(Passive),
        gnd: Some(PowerOut),
        low_drive: Some(Output),
    };
    check(&SolarInput, &ports);
}

#[test]
fn battery_filter() {
    let ports = BatteryFilterPorts {
        inductor: Some(Passive),
        battery: Some(Passive),
        gnd: Some(PowerOut),
    };
    check(&BatteryFilter, &ports);
}

#[test]
fn voltage() {
    let ports = VoltagePorts {
        voltage: Some(Passive),
        gnd: Some(PowerOut),
        out: Some(Input),
    };
    check(&Voltage { lower: "2.2k" }, &ports);
}

#[test]
fn inductor_current() {
    let ports = InductorCurrentPorts {
        inductor: Some(Passive),
        battery: Some(Passive),
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        reference: Some(Output),
        out: Some(Input),
    };
    check(&InductorCurrent, &ports);
}

#[test]
fn temperature() {
    let ports = TemperaturePorts {
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        out: Some(Input),
    };
    check(&Temperature, &ports);
}

#[test]
fn load_switch() {
    let ports = LoadSwitchPorts {
        supply: Some(Passive),
        load: Some(Passive),
        gnd: Some(PowerOut),
        charge_pump: Some(Passive),
        disable: Some(Output),
    };
    check(&LoadSwitch, &ports);
}

#[test]
fn load_current() {
    let ports = LoadCurrentPorts {
        battery: Some(Passive),
        supply: Some(Passive),
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        out: Some(Input),
        fast: Some(Input),
    };
    check(&LoadCurrent, &ports);
}

#[test]
fn selector() {
    let ports = SelectorPorts {
        solar_pos: Some(Passive),
        battery: Some(Passive),
        gnd: Some(PowerOut),
        charge_pump: Some(Passive),
        out: Some(PowerIn),
    };
    check(&Selector, &ports);
}

#[test]
fn supply_3v3() {
    let ports = Supply3v3Ports {
        input: Some(PowerOut),
        gnd: Some(PowerOut),
        v3v3: Some(PowerIn),
    };
    check(&Supply3v3, &ports);
}

#[test]
fn supply_12v() {
    let ports = Supply12vPorts {
        input: Some(PowerOut),
        gnd: Some(PowerOut),
        v12: Some(PowerIn),
    };
    check(&Supply12v, &ports);
}

#[test]
fn charge_pump() {
    let ports = ChargePumpPorts {
        battery: Some(Passive),
        v12: Some(PowerOut),
        gnd: Some(PowerOut),
        clock: Some(Output),
        out: Some(Passive),
    };
    check(&ChargePump, &ports);
}

#[test]
fn mcu() {
    let ports = McuPorts {
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        pwm: HalfBridgePwm {
            high: Some(Input),
            low: Some(Input),
        },
        measurements: Measurements {
            v_solar: Some(Passive),
            v_battery: Some(Passive),
            i_inductor: Some(Passive),
            i_inductor_reference: Some(Input),
            i_load: Some(Passive),
            i_load_fast: Some(Passive),
            temperature: Some(Passive),
        },
        load_disable: Some(Passive),
        charge_pump: Some(Passive),
        can: CanSignals {
            tx: Some(Input),
            rx: Some(Output),
            standby: Some(Input),
        },
        uext: uext_signals(Input, Output),
        flash: Spi {
            sck: Some(Passive),
            miso: Some(Passive),
            mosi: Some(Passive),
            cs: Some(Input),
        },
        leds: [[Some(Passive); 2]; 2],
        peripheral_info: Some(Passive),
    };
    check(&Mcu, &ports);
}

#[test]
fn flash() {
    let ports = FlashPorts {
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        spi: Spi {
            sck: Some(Output),
            miso: Some(Input),
            mosi: Some(Output),
            cs: Some(Output),
        },
    };
    check(&Flash, &ports);
}

#[test]
fn status_led() {
    let ports = StatusLedPorts {
        a: Some(Output),
        b: Some(Output),
    };
    check(&StatusLed { alternative: None }, &ports);
}

#[test]
fn can() {
    let ports = CanPorts {
        battery: Some(Passive),
        v3v3: Some(PowerOut),
        gnd: Some(PowerOut),
        signals: CanSignals {
            tx: Some(Output),
            rx: Some(Input),
            standby: Some(Output),
        },
    };
    check(&Can, &ports);
}
