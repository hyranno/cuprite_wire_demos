//! Part types, generated from the KiCad libraries at compile time.
//!
//! The fields are those of the original: `LCSC` is the order number, `MP` and `MF` are the part number and the manufacturer.
//!
//! Five footprints are not in this repository, so their pads are listed (see `NOTICE`). `symbols/` has a symbol of our own
//! for the module, which KiCad does not have.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    kicad_part,
    parts::{Part, PartExt},
};

kicad_part! {
    pub struct Resistor0402 {
        symbol: "Device:R_Small_US",
        footprint: "Resistor_SMD:R_0402_1005Metric",
        value: param,
    }
}

kicad_part! {
    pub struct Capacitor0402 {
        symbol: "Device:C_Small",
        footprint: "Capacitor_SMD:C_0402_1005Metric",
        value: param,
    }
}

kicad_part! {
    /// The holder of the CR2032. The symbol has passive pins, but the cell is what supplies the board.
    pub struct CoinCell {
        symbol: "Device:Battery_Cell",
        footprint: "kicad:BatteryHolder_Keystone_3002_1x2032",
        footprint_pads: ["1", "2"],
        value: "Battery_Cell",
        pins: { "1" => "positive", "2" => "negative" },
        pin_types: { "1" => power_out, "2" => power_out },
        spice: none,
    }
}

kicad_part! {
    /// Ebyte: a module with the nRF52840, its 32 MHz crystal and the antenna. The pins that are used have names,
    /// those of the ports.
    pub struct E73 {
        symbol: "B_Parasite:E73-2G4M08S1C",
        symbol_dir: "symbols",
        footprint: "snapeda:E73-2G4M08S1C",
        footprint_pads: [
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19",
            "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30", "31", "32", "33", "34", "35", "36", "37",
            "38", "39", "40", "41", "42", "43",
        ],
        value: "E73-2G4M08S1C",
        pins: {
            "19" => "vdd", "23" => "vddh", "25" => "dcch", "5" => "gnd1", "21" => "gnd2", "24" => "gnd3",
            "26" => "p0_18_reset", "37" => "swdio", "39" => "swdclk", "11" => "p0_00_xl1", "13" => "p0_01_xl2",
            "7" => "p0_02_ain0", "3" => "p0_03_ain1", "15" => "p0_05_ain3", "4" => "p0_28_ain4",
            "8" => "p0_29_ain5", "10" => "p0_30_ain6", "43" => "p0_10_nfc2", "33" => "p0_13", "35" => "p0_24",
        },
        fields: { "LCSC" => "C356849" },
    }
}

kicad_part! {
    pub struct Crystal32kHz {
        symbol: "Device:Crystal",
        footprint: "Crystal:Crystal_SMD_3215-2Pin_3.2x1.5mm",
        value: "32.768kHz",
        fields: { "LCSC" => "C32346" },
    }
}

kicad_part! {
    pub struct Ll4148 {
        symbol: "Diode:LL4148",
        footprint: "Diode_SMD:D_MiniMELF",
        value: "LL4148",
        pins: { "1" => "k", "2" => "a" },
        fields: { "LCSC" => "C3011166" },
        sim: {
            library: "models/parts.lib",
            name: "DLL4148",
            pins: { "1" => "K", "2" => "A" },
        },
    }
}

kicad_part! {
    pub struct Led {
        symbol: "Device:LED",
        footprint: "LED_SMD:LED_0603_1608Metric",
        value: "LED",
        pins: { "1" => "k", "2" => "a" },
        fields: { "LCSC" => "C2286" },
    }
}

kicad_part! {
    pub struct Mmbt3906 {
        symbol: "Transistor_BJT:MMBT3906",
        footprint: "Package_TO_SOT_SMD:SOT-23",
        value: "MMBT3906",
        pins: { "1" => "base", "2" => "emitter", "3" => "collector" },
        fields: { "LCSC" => "C2910191" },
        sim: {
            library: "models/parts.lib",
            name: "QMMBT3906",
            pins: { "1" => "B", "2" => "E", "3" => "C" },
        },
    }
}

kicad_part! {
    /// Everlight ALS-PT19, a phototransistor.
    pub struct LightSensor {
        symbol: "Device:Q_Photo_NPN",
        footprint: "snapeda:TR8",
        footprint_pads: ["1", "2"],
        value: "Q_Photo_NPN",
        pins: { "1" => "collector", "2" => "emitter" },
        fields: { "LCSC" => "C146233" },
        sim: {
            library: "models/parts.lib",
            name: "ALS_PT19",
            pins: { "1" => "c", "2" => "e" },
            params: { "amps" => "0" },
        },
    }
}

kicad_part! {
    /// Sensirion: temperature and humidity.
    pub struct Shtc3 {
        symbol: "Sensor_Humidity:SHTC3",
        footprint: "kicad:Sensirion_DFN-4-1EP_2x2mm_P1mm_EP0.7x1.6mm",
        footprint_pads: ["1", "2", "3", "4", "5"],
        value: "SHTC3",
        pins: { "1" => "vdd", "2" => "scl", "3" => "sda", "4" => "vss", "5" => "nc" },
        fields: { "LCSC" => "C194656" },
    }
}

kicad_part! {
    pub struct PushButton {
        symbol: "Switch:SW_Push",
        footprint: "snapeda:SW_B3U-1000P",
        footprint_pads: ["1", "2"],
        value: "B3U-1000P",
        fields: { "LCSC" => "C231329", "MP" => "B3U-1000P", "MF" => "Omron" },
    }
}

kicad_part! {
    /// The same button, with a reference that begins with `RST`, as in the original.
    pub struct ResetButton {
        symbol: "Switch:SW_Push",
        footprint: "snapeda:SW_B3U-1000P",
        footprint_pads: ["1", "2"],
        value: "B3U-1000P",
        ref_prefix: "RST",
        spice: none,
        fields: { "LCSC" => "C231329", "MP" => "B3U-1000P", "MF" => "Omron" },
    }
}

kicad_part! {
    /// A pad on the board, and nothing to buy: see [`test_pad`].
    pub struct TestPad {
        symbol: "Connector:TestPoint",
        footprint: "TestPoint:TestPoint_Pad_D1.0mm",
        spice: excluded,
        value: param,
    }
}

pub fn resistor(value: &str) -> impl Part + use<> {
    let number = match value {
        "470" => "C25117",
        "1k" => "C11702",
        "10k" => "C25744",
        "1M" => "C26083",
        other => panic!("no order number for a resistor of {other}"),
    };
    Resistor0402::new(value).with_field("LCSC", number)
}

pub fn capacitor(value: &str) -> impl Part + use<> {
    let number = match value {
        "12p" => "C1547",
        "1n" => "C1523",
        "100n" => "C1525",
        other => panic!("no order number for a capacitor of {other}"),
    };
    Capacitor0402::new(value).with_field("LCSC", number)
}

/// Adds a part with pins 1 and 2, between `p1` and `p2`.
#[track_caller]
pub fn between(c: &mut CircuitBuilder, name: &str, part: impl Part, p1: Node, p2: Node) {
    let part: Box<dyn Part> = Box::new(part);
    let part = c.instantiate_part(Named(name, part));
    c.connect(part["1"], p1);
    c.connect(part["2"], p2);
}

/// Adds a pad for a probe. Its value is the text next to it on the board.
#[track_caller]
pub fn test_pad(c: &mut CircuitBuilder, name: &str, text: &str, node: Node) {
    let part = TestPad::new(text).exclude_from_bom();
    let pad = c.instantiate_part(Named(name, part));
    c.connect(pad.p1, node);
}
