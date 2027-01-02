//! The firmware uses each pin of the microcontroller for what the board connects to it.
//!
//! The simulation (`closed_loop.rs`) has emulated drivers without these pins. Here the devicetree of the original for this board is compared with
//! the netlist.
//!
//! This test needs the firmware (`build.py`): `MPPT_FIRMWARE=<zephyr.exe> cargo test -p mppt_2420_hc_firmware -- --ignored`

use cuprite_wire::netlist::snapshot::PinRef;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};

const MCU: &str = "/mcu/mcu";

/// The pins of the analog inputs, as in KiCad's symbol of the STM32G431CBTx, which has them from ST.
const ANALOG: [(&str, &str); 5] = [
    ("adc1 11", "pb12"),
    ("adc1 12", "pb1"),
    ("adc1 15", "pb0"),
    ("adc2 1", "pa0"),
    ("adc2 2", "pa1"),
];
/// The temperature of the chip and its reference voltage, which have no pin.
const INTERNAL: [&str; 2] = ["adc1 16", "adc1 18"];

/// What the devicetree calls a pin, and the pin of another part to which it goes on the board.
const WIRES: [(&str, &str, &str); 30] = [
    // The LEDs of the charging and of the load, each between two pins
    ("leds 0", "/led1/r", "2"),
    ("leds 1", "/led1/led", "k1"),
    ("leds 2", "/led2/r", "2"),
    ("leds 3", "/led2/led", "k1"),
    ("load-switch", "/load_switch/r_base", "1"),
    ("can_en", "/can/transceiver", "stb"),
    ("v-low", "/v_battery/r_upper", "2"),
    ("v-high", "/v_solar/r_upper", "2"),
    ("temp-fets", "/temperature/thermistor", "1"),
    ("i-dcdc", "/inductor_current/r_out", "2"),
    ("i-load", "/load_current/r_out", "2"),
    ("tim1_ch1", "/half_bridge/driver", "hi"),
    ("tim1_ch1n", "/half_bridge/driver", "li"),
    ("tim8_ch2", "/charge_pump/r_clock", "2"),
    ("fdcan1_rx", "/can/transceiver", "rxd"),
    ("fdcan1_tx", "/can/transceiver", "txd"),
    ("usart1_tx", "/mcu/uart", "tx"),
    ("usart1_rx", "/mcu/uart", "rx"),
    ("usart2_tx", "/uext/connector", "txd"),
    ("usart2_rx", "/uext/connector", "rxd"),
    ("i2c1_scl", "/uext/connector", "scl"),
    ("i2c1_sda", "/uext/connector", "sda"),
    ("spi1_sck", "/uext/connector", "sck"),
    ("spi1_miso", "/uext/connector", "miso"),
    ("spi1_mosi", "/uext/connector", "mosi"),
    ("spi1_cs", "/uext/connector", "ssel"),
    ("spi2_sck", "/flash/r_sck", "2"),
    ("spi2_miso", "/flash/r_miso", "1"),
    ("spi2_mosi", "/flash/r_mosi", "1"),
    ("spi2_cs", "/flash/flash", "cs"),
];

/// The ports that the board connects and the devicetree does not name.
const OTHER_PORTS: [&str; 7] = [
    // To program the chip
    "pa13", "pa14", //
    // The reference of the current amplifier: the driver of the ADC turns on the DAC by itself.
    "pa4", //
    // The comparator for short circuits, which the firmware does not use (`differences.md`).
    "pa7", //
    // The signal of the peripheral at P3, which it does not use either.
    "pb10", //
    // The resonator
    "pf0", "pf1",
];

/// The names and the ports (`pa6`) of the pins in the source of a devicetree. It reads only the properties that these files have for pins.
fn pins_of(source: &str) -> BTreeMap<String, String> {
    let mut pins = BTreeMap::new();
    let mut add = |name: String, port: String| {
        let before = pins.insert(name.clone(), port);
        assert_eq!(before, None, "{name}");
    };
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
                [property @ ("gpios" | "cs-gpios"), ref gpios @ ..] => {
                    let node = nodes.last().unwrap().trim_start_matches('&');
                    // The port, the number and a flag
                    for (index, gpio) in gpios.chunks(3).enumerate() {
                        let name = if property == "cs-gpios" {
                            format!("{node}_cs")
                        } else if gpios.len() > 3 {
                            format!("{node} {index}")
                        } else {
                            node.into()
                        };
                        let port = gpio[0].strip_prefix("&gpio").unwrap();
                        add(name, format!("p{port}{}", gpio[1]));
                    }
                }
                // `&usart1_tx_pa9`
                ["pinctrl-0", ref labels @ ..] => {
                    for label in labels {
                        let label = label.strip_prefix('&').unwrap();
                        let (name, port) = label.rsplit_once('_').unwrap();
                        add(name.into(), port.into());
                    }
                }
                ["io-channels", adc, channel] => {
                    let input = format!("{} {channel}", adc.strip_prefix('&').unwrap());
                    if INTERNAL.contains(&input.as_str()) {
                        continue;
                    }
                    let pin = ANALOG.iter().find(|(name, _)| *name == input);
                    let (_, port) = pin.unwrap_or_else(|| panic!("{input} is new"));
                    add(nodes.last().unwrap().clone(), port.to_string());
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

#[test]
#[ignore = "needs the firmware: see the README"]
fn the_pins() {
    let program = env::var("MPPT_FIRMWARE").expect("MPPT_FIRMWARE has the path of zephyr.exe");
    // <directory of build.py>/build/zephyr/zephyr.exe
    let workspace = Path::new(&program).ancestors().nth(3).unwrap();
    let directory = workspace.join("firmware/boards/libresolar/mppt_2420_hc");
    // The version 0.2 of the board is the default of the firmware.
    let source: String = ["mppt_2420_hc.dts", "mppt_2420_hc_0_2_0.overlay"]
        .iter()
        .map(|file| fs::read_to_string(directory.join(file)).expect(file))
        .collect();
    let pins = pins_of(&source);

    let board = mppt_2420_hc::board().to_netlist().unwrap().snapshot();
    for (name, port) in &pins {
        let wire = WIRES.iter().find(|(wire, ..)| wire == name);
        let (_, part, pin) = wire.unwrap_or_else(|| panic!("{name} at {port} is new"));
        let net = board.net_of(&PinRef::new(MCU, port));
        let expected = board.net_of(&PinRef::new(*part, *pin));
        assert!(net.is_some(), "{name}: {port} is not connected");
        assert_eq!(net, expected, "{name} at {port}");
    }
    assert_eq!(pins.len(), WIRES.len(), "{pins:?}");

    let named: BTreeSet<&str> = pins.values().map(String::as_str).collect();
    let others: BTreeSet<&str> = (board.nets.iter())
        .filter(|net| net.pins.len() > 1)
        .flat_map(|net| &net.pins)
        .filter(|pin| pin.component == MCU)
        .map(|pin| pin.pin.as_str())
        // The other pins are supplies and the reset.
        .filter(|pin| ["pa", "pb", "pc", "pf"].contains(&&pin[..2]))
        .filter(|pin| !named.contains(pin))
        .collect();
    assert_eq!(others, BTreeSet::from(OTHER_PORTS));
}
