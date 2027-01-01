//! b-parasite of rbaron, a soil moisture sensor that sends its values over Bluetooth and runs from a coin cell, rewritten with
//! cuprite_wire. An unofficial rewrite: see `NOTICE`.

pub mod climate;
pub mod light;
pub mod mcu;
pub mod parts;
pub mod signals;
pub mod soil;

use cuprite_wire::{
    circuit::{BuiltCircuit, CircuitBuilder, Named, Node, References},
    naming::NetLabel,
};

use climate::ClimateSensor;
use light::LightSensor;
use mcu::{Mcu, McuPorts};
use parts::CoinCell;
use soil::SoilSensor;

/// The nets that the simulations need: what is outside of the board, and the signals.
pub struct BoardPorts {
    pub mcu: McuPorts,
    /// The copper in the soil, which is no part of the netlist.
    pub electrode: Node,
}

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

/// The board without references, and its nets.
pub fn circuit() -> (CircuitBuilder, BoardPorts) {
    let mut c = CircuitBuilder::new();
    let mcu = c.instantiate_subcircuit(Named("mcu", Mcu));
    let soil = c.instantiate_subcircuit(Named("soil", SoilSensor));
    let climate = c.instantiate_subcircuit(Named("climate", ClimateSensor));
    let light = c.instantiate_subcircuit(Named("light", LightSensor));

    // There is no regulator: everything runs from the voltage of the cell.
    let battery = c.instantiate_part(Named("battery", CoinCell::new()));
    for node in [mcu.v3, climate.v3] {
        c.connect(node, battery.positive);
    }
    for node in [mcu.gnd, soil.gnd, climate.gnd, light.gnd] {
        c.connect(node, battery.negative);
    }
    c.connect_interface(&mcu.soil, &soil.signals);
    c.connect_interface(&mcu.light, &light.signals);
    c.connect_interface(&mcu.i2c, &climate.i2c);

    for (node, name) in [
        (mcu.gnd, "GND"),
        (mcu.v3, "+3V0"),
        (mcu.soil.pwm, "PWM"),
        (mcu.soil.level, "SENS_OUT"),
        (soil.electrode, "CPARA"),
        (mcu.light.supply, "PHOTO_V"),
        (mcu.light.level, "PHOTO_OUT"),
        (mcu.i2c.scl, "SCL"),
        (mcu.i2c.sda, "SDA"),
    ] {
        c.label(node, NetLabel::global(name));
    }
    let ports = BoardPorts {
        electrode: soil.electrode,
        mcu,
    };
    (c, ports)
}
