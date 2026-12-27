//! Part types, generated from the KiCad libraries at compile time. Everything is through-hole.
//!
//! The models in `models/parts.lib` are for the simulations in `tests/`.

use cuprite_wire::{
    circuit::{CircuitBuilder, IntoPart, Named, Node},
    kicad_part,
    parts::{Part, PartExt},
    spice::variation::Tolerance,
};

kicad_part! {
    /// 0.25 W or 0.5 W.
    pub struct Resistor {
        symbol: "Device:R",
        footprint: "Resistor_THT:R_Axial_DIN0207_L6.3mm_D2.5mm_P10.16mm_Horizontal",
        value: param,
    }
}

kicad_part! {
    /// The place of a power resistor, 20 mm long.
    pub struct PowerResistor {
        symbol: "Device:R",
        footprint: "Resistor_THT:R_Axial_Power_L20.0mm_W6.4mm_P22.40mm",
        value: param,
    }
}

kicad_part! {
    /// Cement, 5 W.
    pub struct ShuntResistor {
        symbol: "Device:R",
        footprint: "Resistor_THT:R_Axial_Power_L25.0mm_W9.0mm_P30.48mm",
        value: param,
        ref_prefix: "RS",
    }
}

kicad_part! {
    /// Ceramic.
    pub struct DiscCapacitor {
        symbol: "Device:C",
        footprint: "Capacitor_THT:C_Disc_D5.0mm_W2.5mm_P5.00mm",
        value: param,
    }
}

kicad_part! {
    pub struct FilmCapacitor {
        symbol: "Device:C",
        footprint: "Capacitor_THT:C_Rect_L7.2mm_W2.5mm_P5.00mm_FKS2_FKP2_MKS2_MKP2",
        value: param,
    }
}

kicad_part! {
    /// Aluminium electrolytic, 47 µF, 6.3 mm. Pin 1 is positive. Simulated without series resistance unless a test sets
    /// `esr`.
    pub struct Electrolytic {
        symbol: "Device:C_Polarized",
        footprint: "Capacitor_THT:CP_Radial_D6.3mm_P2.50mm",
        value: "47uF",
        sim: {
            library: "models/parts.lib",
            name: "ELECTROLYTIC",
            pins: { "1" => "p", "2" => "n" },
            params: { "c" => "47u", "esr" => "1m" },
        },
    }
}

kicad_part! {
    /// Aluminium electrolytic, 18 mm. Pin 1 is positive.
    pub struct BulkElectrolytic {
        symbol: "Device:C_Polarized",
        footprint: "Capacitor_THT:CP_Radial_D18.0mm_P7.50mm",
        value: param,
    }
}

kicad_part! {
    /// Rectifier, 3 A.
    pub struct D1n5408 {
        symbol: "Diode:1N5408",
        footprint: "Diode_THT:D_DO-201AD_P15.24mm_Horizontal",
        value: "1N5408",
        pins: { "1" => "k", "2" => "a" },
        sim: {
            library: "models/parts.lib",
            name: "D1N5408",
            pins: { "1" => "K", "2" => "A" },
        },
    }
}

kicad_part! {
    pub struct D1n4148 {
        symbol: "Diode:1N4148",
        footprint: "Diode_THT:D_DO-35_SOD27_P7.62mm_Horizontal",
        value: "1N4148",
        pins: { "1" => "k", "2" => "a" },
        sim: {
            library: "models/parts.lib",
            name: "D1N4148",
            pins: { "1" => "K", "2" => "A" },
        },
    }
}

kicad_part! {
    /// Zener diode, 5.1 V.
    pub struct Bzx55c5v1 {
        symbol: "Device:D_Zener",
        footprint: "Diode_THT:D_DO-35_SOD27_P7.62mm_Horizontal",
        value: "BZX55C5V1",
        pins: { "1" => "k", "2" => "a" },
        sim: {
            library: "models/parts.lib",
            name: "BZX55C5V1",
            pins: { "1" => "k", "2" => "a" },
            params: { "vz" => "5.1" },
        },
    }
}

kicad_part! {
    /// A header for the wires to the LED on the front panel.
    pub struct PanelLed {
        symbol: "Device:LED",
        footprint: "Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical",
        value: "LED",
        ref_prefix: "LED",
        pins: { "1" => "k", "2" => "a" },
        sim: {
            library: "models/parts.lib",
            name: "LED_RED",
            pins: { "1" => "K", "2" => "A" },
        },
    }
}

kicad_part! {
    /// NPN, small signal.
    pub struct Bc547 {
        symbol: "Transistor_BJT:BC547",
        footprint: "Package_TO_SOT_THT:TO-92_Inline",
        value: "BC547",
        pins: { "1" => "c", "2" => "b", "3" => "e" },
        sim: {
            library: "models/parts.lib",
            name: "QBC547",
            pins: { "1" => "C", "2" => "B", "3" => "E" },
        },
    }
}

kicad_part! {
    /// PNP, small signal.
    pub struct Bc557 {
        symbol: "Transistor_BJT:BC557",
        footprint: "Package_TO_SOT_THT:TO-92_Inline",
        value: "BC557",
        pins: { "1" => "c", "2" => "b", "3" => "e" },
        sim: {
            library: "models/parts.lib",
            name: "QBC557",
            pins: { "1" => "C", "2" => "B", "3" => "E" },
        },
    }
}

kicad_part! {
    /// NPN, 1.5 A. Needs a small heatsink.
    pub struct Bd139 {
        symbol: "Transistor_BJT:BD139",
        footprint: "Package_TO_SOT_THT:TO-126-3_Vertical",
        value: "BD139-16",
        pins: { "1" => "e", "2" => "c", "3" => "b" },
        sim: {
            library: "models/parts.lib",
            name: "QBD139",
            pins: { "1" => "E", "2" => "C", "3" => "B" },
        },
    }
}

kicad_part! {
    /// NPN, 15 A, in a TO-3 case on a heatsink with a fan. The board only has a terminal block for its wires.
    pub struct Offboard2n3055 {
        symbol: "Transistor_BJT:Q_NPN_CBE",
        footprint: "TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-3_1x03_P5.00mm_Horizontal",
        value: "2N3055",
        pins: { "1" => "c", "2" => "b", "3" => "e" },
        sim: {
            library: "models/parts.lib",
            name: "Q2N3055",
            pins: { "1" => "C", "2" => "B", "3" => "E" },
        },
    }
}

kicad_part! {
    /// Op-amp with a low offset. Its offset is not trimmed here.
    pub struct Op07 {
        symbol: "Amplifier_Operational:OP07",
        footprint: "Package_DIP:DIP-8_W7.62mm",
        value: "OP07",
        pins: {
            "1" => "trim1", "2" => "in_n", "3" => "in_p", "4" => "v_neg",
            "5" => "nc", "6" => "out", "7" => "v_pos", "8" => "trim2",
        },
        sim: {
            library: "models/parts.lib",
            name: "OP07_AMP",
            pins: { "3" => "inp", "2" => "inn", "7" => "vp", "4" => "vn", "6" => "out" },
            unused: ["1", "5", "8"],
        },
    }
}

kicad_part! {
    pub struct Header1x03 {
        symbol: "Connector_Generic:Conn_01x03",
        footprint: "Connector_PinHeader_2.54mm:PinHeader_1x03_P2.54mm_Vertical",
        value: param,
        spice: excluded,
    }
}

kicad_part! {
    pub struct Terminal1x02 {
        symbol: "Connector_Generic:Conn_01x02",
        footprint: "TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-2-5.08_1x02_P5.08mm_Horizontal",
        value: param,
        spice: excluded,
    }
}

/// The Zener diode with the range of its datasheet, 4.8 V to 5.4 V.
pub fn zener() -> impl Part {
    Bzx55c5v1::new().with_param_tolerance("vz", Tolerance::absolute(-0.3, 0.3))
}

/// The output capacitor. Its series resistance is not known: small ones of 47 µF have some tenths of an ohm.
pub fn output_capacitor() -> impl Part {
    Electrolytic::new().with_param_tolerance("esr", Tolerance::absolute(0.0, 1.0))
}

/// Adds a part with pins 1 and 2, between `p1` and `p2`.
pub fn between(c: &mut CircuitBuilder, name: &str, part: impl Part, p1: Node, p2: Node) {
    let part: Box<dyn Part> = Box::new(part);
    let part = c.instantiate_part(Named(name, part));
    c.connect(part["1"], p1);
    c.connect(part["2"], p2);
}

/// Adds a diode of any type from `a` to `k`.
pub fn diode(c: &mut CircuitBuilder, name: &str, part: impl Part, a: Node, k: Node) {
    let part: Box<dyn Part> = Box::new(part);
    let part = c.instantiate_part(Named(name, part));
    c.connect(part["a"], a);
    c.connect(part["k"], k);
}

/// Adds an op-amp with its supply, and leaves the pins for the offset open.
pub fn op_amp(
    c: &mut CircuitBuilder,
    name: &str,
    part: impl IntoPart<Pins = Op07Nodes>,
    v_pos: Node,
    v_neg: Node,
) -> Op07Nodes {
    let amp = c.instantiate_part(Named(name, part));
    c.connect(amp.v_pos, v_pos);
    c.connect(amp.v_neg, v_neg);
    for pin in [amp.trim1, amp.trim2, amp.nc] {
        c.no_connect(pin);
    }
    amp
}
