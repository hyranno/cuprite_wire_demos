//! The firmware uses each pin of the microcontroller for what the board connects to it.
//!
//! In the simulation (`wake.rs`) the pins are numbers in the code around the firmware, so it would run with a wrong wire too. Here the
//! devicetree of the original for this board is compared with the netlist.
//!
//! These tests need the firmware (`build.py`): `PARASITE_FIRMWARE=<directory> cargo test -p b_parasite_firmware -- --ignored`

use cuprite_wire::netlist::snapshot::{NetlistSnapshot, PinRef, SnapshotNet};
use std::{collections::BTreeSet, env, fs, path::Path};

const MODULE: &str = "/mcu/module";

/// The ports of the analog inputs AIN0 to AIN7 (nRF52840 Product Specification v1.1, pin assignments).
const ANALOG: [&str; 8] = [
    "P0.02", "P0.03", "P0.04", "P0.05", "P0.28", "P0.29", "P0.30", "P0.31",
];

enum Wire {
    /// To this pin of another part.
    To(&'static str, &'static str),
    /// The module has the pin, and nothing is connected to it.
    Nothing,
    /// The module does not lead the port to a pin.
    NoPin,
}

/// What the devicetree calls a pin, and where it goes on the board.
const WIRES: [(&str, Wire); 11] = [
    ("led_0", Wire::To("/mcu/r_led", "2")),
    ("button_0", Wire::To("/mcu/button", "1")),
    ("PWM_OUT0", Wire::To("/soil/r_charge", "1")),
    ("channel@0", Wire::To("/soil/c_peak", "1")),
    (
        "photo_transistor_enable",
        Wire::To("/light/sensor", "collector"),
    ),
    ("channel@1", Wire::To("/light/sensor", "emitter")),
    ("TWIM_SCL", Wire::To("/climate/sensor", "scl")),
    ("TWIM_SDA", Wire::To("/climate/sensor", "sda")),
    // See `differences.md`.
    ("fast_disch", Wire::Nothing),
    // The UART is disabled.
    ("UART_TX", Wire::NoPin),
    ("UART_RX", Wire::NoPin),
];

/// The pins that the board connects and the devicetree does not name: the supplies, the crystal, and those to program the chip.
const OTHER_PINS: [&str; 10] = [
    "gnd1",
    "gnd2",
    "p0_00_xl1",
    "p0_01_xl2",
    "p0_10_nfc2",
    "p0_18_reset",
    "swdclk",
    "swdio",
    "vdd",
    "vddh",
];

/// The names and the ports (`P0.28`) of the pins in the source of a devicetree. It reads only the properties that these files have for pins.
fn pins_of(source: &str) -> BTreeSet<(String, String)> {
    let mut pins = BTreeSet::new();
    let mut nodes: Vec<String> = Vec::new();
    for (property, end) in statements(source) {
        let words: Vec<&str> = property
            .split(|c: char| c.is_whitespace() || "<>(),=".contains(c))
            .filter(|word| !word.is_empty())
            .collect();
        match end {
            '{' => nodes.push(words.last().unwrap().to_string()),
            '}' => drop(nodes.pop().unwrap()),
            _ => match words[..] {
                ["gpios", port, pin, ..] => {
                    let port = port.strip_prefix("&gpio").unwrap();
                    let name = nodes.last().unwrap().clone();
                    pins.insert((name, format!("P{port}.{pin:0>2}")));
                }
                ["psels", ref selections @ ..] => {
                    for selection in selections.chunks(4) {
                        let ["NRF_PSEL", name, port, pin] = selection else {
                            panic!("{property}");
                        };
                        pins.insert((name.to_string(), format!("P{port}.{pin:0>2}")));
                    }
                }
                // The battery is measured inside of the chip.
                ["zephyr", "input-positive", "NRF_SAADC_VDD"] => {}
                ["zephyr", "input-positive", input] => {
                    let input = input.strip_prefix("NRF_SAADC_AIN").unwrap();
                    let port = ANALOG[input.parse::<usize>().unwrap()];
                    pins.insert((nodes.last().unwrap().clone(), port.into()));
                }
                _ => {}
            },
        }
    }
    assert!(nodes.is_empty(), "{nodes:?}");
    pins
}

/// The source without comments and includes, cut after each `{`, `}` and `;`.
fn statements(source: &str) -> Vec<(String, char)> {
    let mut text = String::new();
    let mut rest = source;
    while let Some((before, comment)) = rest.split_once("/*") {
        text += before;
        rest = comment.split_once("*/").unwrap().1;
    }
    text += rest;
    let lines = text
        .lines()
        .map(|line| line.split("//").next().unwrap())
        .filter(|line| !line.starts_with("#include"));
    let text = lines.collect::<Vec<_>>().join("\n");
    text.split_inclusive(['{', '}', ';'])
        .filter_map(|part| {
            let end = part.chars().last()?;
            "{};"
                .contains(end)
                .then(|| (part[..part.len() - 1].trim().to_string(), end))
        })
        .collect()
}

/// The pins of the original for the version 2.0.0 of the board with the nRF52840.
fn original() -> BTreeSet<(String, String)> {
    let workspace =
        env::var("PARASITE_FIRMWARE").expect("PARASITE_FIRMWARE is the directory of build.py");
    let directory = Path::new(&workspace).join("firmware/code/prstlib/boards/bparasite");
    [
        "bparasite_nrf52840.dts",
        "bparasite_nrf52840-pinctrl.dtsi",
        "bparasite_nrf52840_2_0_0.overlay",
    ]
    .iter()
    .flat_map(|file| pins_of(&fs::read_to_string(directory.join(file)).expect(file)))
    .collect()
}

/// The pin of the module at the net, if it is that of the port. The part has names only for the pins that are connected; for the others the name of the
/// net has that of the symbol.
fn is_port(net: &SnapshotNet, pin: &PinRef, port: &str) -> bool {
    let name = port.to_lowercase().replace('.', "_");
    pin.component == MODULE
        && (pin.pin == name
            || pin.pin.starts_with(&format!("{name}_"))
            || net.name.starts_with(&format!("unconnected-(U1-{port}-")))
}

fn board() -> NetlistSnapshot {
    b_parasite::board().to_netlist().unwrap().snapshot()
}

#[test]
#[ignore = "needs the firmware: see the README"]
fn the_pins() {
    let board = board();
    let pins = original();
    let mut named = BTreeSet::new();
    for (name, port) in &pins {
        let wire = WIRES.iter().find(|(wire, _)| wire == name);
        let (_, wire) = wire.unwrap_or_else(|| panic!("{name} at {port} is new"));
        let found = board.nets.iter().find_map(|net| {
            let pin = net.pins.iter().find(|pin| is_port(net, pin, port))?;
            Some((net, pin))
        });
        match (wire, found) {
            (Wire::To(part, pin), Some((net, own))) => {
                let other = PinRef::new(*part, *pin);
                assert!(net.pins.contains(&other), "{name} at {port}: {net:?}");
                named.insert(own.pin.as_str());
            }
            (Wire::Nothing, Some((net, _))) => {
                assert_eq!(net.pins.len(), 1, "{name} at {port}: {net:?}");
            }
            (Wire::NoPin, None) => {}
            (_, found) => panic!("{name} at {port}: {found:?}"),
        }
    }
    assert_eq!(pins.len(), WIRES.len(), "{pins:?}");

    let others: BTreeSet<&str> = (board.nets.iter())
        .filter(|net| net.pins.len() > 1)
        .flat_map(|net| &net.pins)
        .filter(|pin| pin.component == MODULE && !named.contains(pin.pin.as_str()))
        .map(|pin| pin.pin.as_str())
        .collect();
    assert_eq!(others, BTreeSet::from(OTHER_PINS));
}

/// The devicetree for the simulation has the same pins, where it has any.
#[test]
#[ignore = "needs the firmware: see the README"]
fn the_pins_of_the_simulation() {
    let pins = pins_of(include_str!("../glue/board.overlay"));
    // The I2C and the PWM of the simulation have no pins.
    assert_eq!(pins.len(), 6, "{pins:?}");
    let original = original();
    for pin in &pins {
        assert!(original.contains(pin), "{pin:?}");
    }
}
