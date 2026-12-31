//! The solar charge controller MPPT 2420 HC of Libre Solar, 80 V and 20 A, rewritten with cuprite_wire. An unofficial
//! rewrite: see `NOTICE`.

pub mod can;
pub mod connectors;
pub mod dcdc;
pub mod load_switch;
pub mod mcu;
pub mod measurement;
pub mod parts;
pub mod signals;
pub mod supply;

use cuprite_wire::{
    circuit::{BuiltCircuit, CircuitBuilder, Named, References},
    naming::NetLabel,
};

use can::Can;
use connectors::{TerminalPorts, Terminals, Uext};
use dcdc::{BatteryFilter, HalfBridge, SolarInput};
use load_switch::{LoadCurrent, LoadSwitch};
use mcu::{Flash, Mcu, StatusLed};
use measurement::{InductorCurrent, Temperature, Voltage};
use parts::{Fiducial, LibreSolarLogo, MountingHole, OpenHardwareLogo};
use supply::{ChargePump, Selector, Supply3v3, Supply12v};

/// The whole board, with the references of the original.
pub fn board() -> BuiltCircuit {
    let (circuit, _) = circuit();
    circuit.build(&()).with_references(references())
}

/// The table `[refs]` of `refs.toml`, which the comparison with the original reads too.
fn references() -> References {
    let config: toml::Table = include_str!("../refs.toml").parse().expect("valid TOML");
    let refs = config["refs"].as_table().expect("[refs] is a table");
    refs.iter()
        .map(|(path, reference)| (path, reference.as_str().expect("a reference is a string")))
        .collect()
}

/// The board without references, and the nets at its terminals: what is outside of it can be added there.
pub fn circuit() -> (CircuitBuilder, TerminalPorts) {
    let mut c = CircuitBuilder::new();
    let terminals = c.instantiate_subcircuit(Named("terminals", Terminals));

    let solar_input = c.instantiate_subcircuit(Named("solar_input", SolarInput));
    let half_bridge = c.instantiate_subcircuit(Named("half_bridge", HalfBridge));
    let inductor_current = c.instantiate_subcircuit(Named("inductor_current", InductorCurrent));
    let battery_filter = c.instantiate_subcircuit(Named("battery_filter", BatteryFilter));
    let v_solar = c.instantiate_subcircuit(Named("v_solar", Voltage { lower: "2.2k" }));
    let v_battery = c.instantiate_subcircuit(Named("v_battery", Voltage { lower: "5.6k" }));

    let load_current = c.instantiate_subcircuit(Named("load_current", LoadCurrent));
    let load_switch = c.instantiate_subcircuit(Named("load_switch", LoadSwitch));

    let selector = c.instantiate_subcircuit(Named("selector", Selector));
    let supply_3v3 = c.instantiate_subcircuit(Named("supply_3v3", Supply3v3));
    let supply_12v = c.instantiate_subcircuit(Named("supply_12v", Supply12v));
    let charge_pump = c.instantiate_subcircuit(Named("charge_pump", ChargePump));

    let mcu = c.instantiate_subcircuit(Named("mcu", Mcu));
    let flash = c.instantiate_subcircuit(Named("flash", Flash));
    let temperature = c.instantiate_subcircuit(Named("temperature", Temperature));
    let uext = c.instantiate_subcircuit(Named("uext", Uext));
    let can = c.instantiate_subcircuit(Named("can", Can));
    let alternatives = [Some("Vishay VLMKG3400-GS08"), None];
    for (i, alternative) in alternatives.into_iter().enumerate() {
        let name = format!("led{}", i + 1);
        let led = c.instantiate_subcircuit(Named(&name, StatusLed { alternative }));
        c.connect_interface(&[led.a, led.b], &mcu.leds[i]);
    }

    let gnd = terminals.gnd;
    for block_gnd in [
        solar_input.gnd,
        half_bridge.gnd,
        inductor_current.gnd,
        battery_filter.gnd,
        v_solar.gnd,
        v_battery.gnd,
        load_current.gnd,
        load_switch.gnd,
        selector.gnd,
        supply_3v3.gnd,
        supply_12v.gnd,
        charge_pump.gnd,
        mcu.gnd,
        flash.gnd,
        temperature.gnd,
        uext.gnd,
        can.gnd,
    ] {
        c.connect(block_gnd, gnd);
    }
    // The solar side.
    let solar_pos = terminals.solar_pos;
    c.connect(solar_input.solar_pos, solar_pos);
    c.connect(solar_input.solar_neg, terminals.solar_neg);
    c.connect(half_bridge.solar_pos, solar_pos);
    c.connect(v_solar.voltage, solar_pos);
    c.connect(selector.solar_pos, solar_pos);
    c.connect(solar_input.low_drive, half_bridge.low_drive);
    c.connect(inductor_current.inductor, half_bridge.inductor);
    c.connect(battery_filter.inductor, half_bridge.inductor);
    // The battery side.
    let battery = terminals.battery;
    for node in [
        inductor_current.battery,
        battery_filter.battery,
        v_battery.voltage,
        load_current.battery,
        selector.battery,
        charge_pump.battery,
        can.battery,
    ] {
        c.connect(node, battery);
    }
    c.connect(load_switch.supply, load_current.supply);
    c.connect(terminals.always_on, load_current.supply);
    c.connect(load_switch.load, terminals.load);
    // The supplies of the board.
    c.connect(supply_3v3.input, selector.out);
    c.connect(supply_12v.input, selector.out);
    c.connect(half_bridge.v12, supply_12v.v12);
    c.connect(charge_pump.v12, supply_12v.v12);
    c.connect(selector.charge_pump, charge_pump.out);
    c.connect(load_switch.charge_pump, charge_pump.out);
    for node in [
        inductor_current.v3v3,
        load_current.v3v3,
        mcu.v3v3,
        flash.v3v3,
        temperature.v3v3,
        uext.v3v3,
        can.v3v3,
    ] {
        c.connect(node, supply_3v3.v3v3);
    }
    // The microcontroller.
    c.connect_interface(&mcu.pwm, &half_bridge.pwm);
    c.connect_interface(&mcu.can, &can.signals);
    c.connect_interface(&mcu.uext, &uext.signals);
    c.connect_interface(&mcu.flash, &flash.spi);
    let measured = &mcu.measurements;
    for (node, signal) in [
        (measured.v_solar, v_solar.out),
        (measured.v_battery, v_battery.out),
        (measured.i_inductor, inductor_current.out),
        (measured.i_inductor_reference, inductor_current.reference),
        (measured.i_load, load_current.out),
        (measured.i_load_fast, load_current.fast),
        (measured.temperature, temperature.out),
        (mcu.load_disable, load_switch.disable),
        (mcu.charge_pump, charge_pump.clock),
        (mcu.peripheral_info, terminals.peripheral_info),
    ] {
        c.connect(node, signal);
    }

    for name in ["hole1", "hole2", "hole3", "hole4"] {
        c.instantiate_part(Named(name, MountingHole::new()));
    }
    for name in ["fiducial1", "fiducial2", "fiducial3"] {
        c.instantiate_part(Named(name, Fiducial::new()));
    }
    c.instantiate_part(Named("logo", LibreSolarLogo::new()));
    c.instantiate_part(Named("open_hardware_logo", OpenHardwareLogo::new()));

    for (node, name) in [
        (gnd, "GND"),
        (battery, "VBUS"),
        (supply_12v.v12, "+12V"),
        (supply_3v3.v3v3, "+3.3V"),
    ] {
        c.label(node, NetLabel::global(name));
    }
    for (node, name) in [
        (solar_pos, "DCDC_HV+"),
        (terminals.solar_neg, "DCDC_HV-"),
        (load_current.supply, "MEAS_LV+"),
        (terminals.load, "LOAD+"),
        (selector.out, "SUPPLY_INPUT"),
        (charge_pump.out, "CP_OUT"),
        (mcu.pwm.high, "PWM_HS"),
        (mcu.pwm.low, "PWM_LS"),
        (measured.v_solar, "V_DCDC_H"),
        (measured.v_battery, "V_DCDC_L"),
        (measured.i_inductor, "I_DCDC"),
        (measured.i_inductor_reference, "I_DCDC_REF"),
        (measured.i_load, "I_LOAD"),
        (measured.i_load_fast, "I_LOAD_COMP"),
        (measured.temperature, "ADC1_IN11"),
        (mcu.load_disable, "LOAD_DIS"),
        (mcu.charge_pump, "TIM8_CH2"),
        (mcu.peripheral_info, "PWR_INFO"),
        (mcu.can.tx, "CAN_TX"),
        (mcu.can.rx, "CAN_RX"),
        (mcu.can.standby, "CAN_STB"),
        (mcu.uext.uart.tx, "USART2_TX"),
        (mcu.uext.uart.rx, "USART2_RX"),
        (mcu.uext.i2c.scl, "I2C1_SCL"),
        (mcu.uext.i2c.sda, "I2C1_SDA"),
        (mcu.uext.spi.sck, "SPI1_SCK"),
        (mcu.uext.spi.miso, "SPI1_MISO"),
        (mcu.uext.spi.mosi, "SPI1_MOSI"),
        (mcu.uext.spi.cs, "SPI1_SSEL"),
        (mcu.flash.sck, "SPI2_SCK"),
        (mcu.flash.miso, "SPI2_MISO"),
        (mcu.flash.mosi, "SPI2_MOSI"),
        (mcu.flash.cs, "SPI2_CS"),
    ] {
        c.label(node, NetLabel::local(name));
    }
    (c, terminals)
}
