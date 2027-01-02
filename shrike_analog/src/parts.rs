//! Part types, generated from the KiCad libraries at compile time.
//!
//! The fields are those of the original: `MFR_PN` is the maker and its part number, `DigiKey` and `LCSC` are order
//! numbers, and `Assembly` tells whether the part is soldered by a machine (`smd`) or by hand (`tht`).
//!
//! The footprint of the module is not in this repository, so its pads are listed (see `NOTICE`). `symbols/` has a symbol of
//! our own for it. The other footprints are those of KiCad, which the original has copies of.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    kicad_part,
    parts::{Part, PartExt},
};

kicad_part! {
    pub struct Resistor1206 {
        symbol: "Device:R",
        footprint: "Resistor_SMD:R_1206_3216Metric",
        value: param,
    }
}

kicad_part! {
    pub struct Capacitor1206 {
        symbol: "Device:C",
        footprint: "Capacitor_SMD:C_1206_3216Metric",
        value: param,
    }
}

kicad_part! {
    /// 390 Ω at 100 MHz.
    pub struct FerriteBead {
        symbol: "Device:FerriteBead_Small",
        footprint: "Inductor_SMD:L_1206_3216Metric",
        value: "BLM31PG391SN1L",
        fields: {
            "MFR_PN" => "Murata BLM31PG391SN1L",
            "DigiKey" => "490-5229-1-ND",
            "LCSC" => "C397308",
            "Assembly" => "smd",
        },
        sim: {
            library: "models/parts.lib",
            name: "FERRITE_390",
            pins: { "1" => "1", "2" => "2" },
        },
    }
}

kicad_part! {
    /// Against static electricity, in both directions. Not fitted: see [`esd_protection`].
    pub struct EsdDiode {
        symbol: "Device:D_TVS",
        footprint: "Diode_SMD:D_SOD-323_HandSoldering",
        value: "ESDSLC3V3D3B",
        fields: {
            "MFR_PN" => "MCC ESDSLC3V3D3B-TP",
            "DigiKey" => "353-ESDSLC3V3D3B-TPCT-ND",
            "LCSC" => "C779170",
            "Assembly" => "smd",
        },
        spice: excluded,
    }
}

kicad_part! {
    pub struct D1n4148w {
        symbol: "Device:D",
        footprint: "Diode_SMD:D_SOD-123",
        value: "1N4148W",
        pins: { "1" => "k", "2" => "a" },
        fields: {
            "MFR_PN" => "MCC 1N4148W-TP",
            "DigiKey" => "1N4148WTPMSCT-ND",
            "LCSC" => "C83528",
            "Assembly" => "smd",
        },
        sim: {
            library: "models/parts.lib",
            name: "D1N4148W_MCC",
            pins: { "1" => "k", "2" => "a" },
        },
    }
}

kicad_part! {
    /// Two comparators with push-pull outputs, 40 ns. KiCad has no symbol for it, so it is that of another type with the same
    /// pins, which the original took from the datasheet (SBOS561C, figure 5-2). Unit 3 is the supply.
    pub struct Tlv3202 {
        symbol: "Comparator:MCP6562",
        footprint: "Package_SO:SOIC-8_3.9x4.9mm_P1.27mm",
        value: "TLV3202AIDR",
        unit_pins: { "1" => "out", "2" => "in_n", "3" => "in_p", "4" => "gnd", "8" => "vcc" },
        fields: {
            "MFR_PN" => "Texas Instruments TLV3202AIDR",
            "DigiKey" => "296-34773-1-ND",
            "LCSC" => "C129325",
            "Assembly" => "smd",
        },
        sim: [
            {
                library: "models/parts.lib",
                name: "TLV3202_COMP",
                pins: { "3" => "inp", "2" => "inn", "8" => "vp", "4" => "vn", "1" => "out" },
                suffix: "A",
            },
            {
                library: "models/parts.lib",
                name: "TLV3202_COMP",
                pins: { "5" => "inp", "6" => "inn", "8" => "vp", "4" => "vn", "7" => "out" },
                suffix: "B",
            },
        ],
    }
}

kicad_part! {
    /// Four amplifiers with rail-to-rail inputs and outputs, 1 MHz. Unit 5 is the supply.
    pub struct Mcp6004 {
        symbol: "Amplifier_Operational:MCP6004",
        footprint: "Package_SO:SOIC-14_3.9x8.7mm_P1.27mm",
        value: "MCP6004-I/SL",
        unit_pins: { "1" => "out", "2" => "in_n", "3" => "in_p", "4" => "vdd", "11" => "vss" },
        fields: {
            "MFR_PN" => "Microchip MCP6004-I/SL",
            "DigiKey" => "MCP6004-I/SL-ND",
            "LCSC" => "C1346056",
            "Assembly" => "smd",
        },
        sim: [
            {
                library: "models/parts.lib",
                name: "MCP6004_AMP",
                pins: { "3" => "inp", "2" => "inn", "4" => "vp", "11" => "vn", "1" => "out" },
                suffix: "A",
            },
            {
                library: "models/parts.lib",
                name: "MCP6004_AMP",
                pins: { "5" => "inp", "6" => "inn", "4" => "vp", "11" => "vn", "7" => "out" },
                suffix: "B",
            },
            {
                library: "models/parts.lib",
                name: "MCP6004_AMP",
                pins: { "10" => "inp", "9" => "inn", "4" => "vp", "11" => "vn", "8" => "out" },
                suffix: "C",
            },
            {
                library: "models/parts.lib",
                name: "MCP6004_AMP",
                pins: { "12" => "inp", "13" => "inn", "4" => "vp", "11" => "vn", "14" => "out" },
                suffix: "D",
            },
        ],
    }
}

kicad_part! {
    /// Vicharak: a board with an RP2040 (the pins `gp...`) and the FPGA SLG47910 (`f...`). It plugs into sockets, which are what the order
    /// numbers are for. Pads `A` and `B` are its two rows of 19 pins, `P` its PMOD connector.
    ///
    /// The directions are those that the firmware and the gateware of the original give to the pins.
    pub struct ShrikeLite {
        symbol: "Shrike_Analog:Shrike_Lite",
        symbol_dir: "symbols",
        footprint: "ShrikeAnalog:Vicharak_ShrikeLite_v1r0.5_Socketed",
        footprint_pads: [
            "A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "A9", "A10", "A11", "A12", "A13", "A14", "A15", "A16", "A17",
            "A18", "A19", "B1", "B2", "B3", "B4", "B5", "B6", "B7", "B8", "B9", "B10", "B11", "B12", "B13", "B14", "B15",
            "B16", "B17", "B18", "B19", "P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8", "P9", "P10", "P11", "P12",
        ],
        value: "Shrike Lite v1 r0.5",
        pins: {
            "A2" => "v3_a", "B2" => "v3_b",
            "A8" => "gnd_a8", "A13" => "gnd_a13", "B7" => "gnd_b7", "B13" => "gnd_b13", "B19" => "gnd_b19",
            "P3" => "gnd_p3", "P4" => "gnd_p4",
            "A3" => "gp5", "A4" => "gp6", "A11" => "gp14", "A12" => "gp15", "B18" => "gp16", "B17" => "gp17",
            "B16" => "gp18", "B15" => "gp19", "B14" => "gp20", "B12" => "gp21", "B11" => "gp22", "B10" => "gp23",
            "B9" => "gp24", "B8" => "gp25", "B6" => "gp26", "B5" => "gp27", "B4" => "gp28", "B3" => "gp29",
            "P5" => "f9", "P6" => "f8", "P7" => "f11", "P8" => "f10", "P9" => "f13", "P10" => "f12",
        },
        pin_types: {
            "A3" => input, "A4" => input,
            "A11" => output, "A12" => output, "B18" => output, "B17" => output,
            "B16" => output, "B15" => output, "B14" => output, "B12" => output,
            "B11" => input, "B10" => input, "B9" => input, "B8" => input,
            "B6" => input, "B5" => input, "B4" => input, "B3" => input,
            "P5" => output, "P6" => output, "P7" => output, "P8" => input, "P9" => input, "P10" => output,
        },
        fields: {
            "MFR_PN" => "Sullins PPTC191LFBN-RC x2 (1x19 female, 8.5mm)",
            "DigiKey" => "S7017-ND",
            "LCSC" => "C7509529 x2",
            "Assembly" => "tht",
        },
        spice: excluded,
    }
}

kicad_part! {
    pub struct Header1x08 {
        symbol: "Connector_Generic:Conn_01x08",
        footprint: "Connector_PinHeader_2.54mm:PinHeader_1x08_P2.54mm_Vertical",
        value: param,
        fields: {
            "MFR_PN" => "Sullins PEC08SAAN", "DigiKey" => "35-PEC08SAAN-ND", "Assembly" => "tht",
        },
        spice: excluded,
    }
}

kicad_part! {
    /// Two rows of 8 pins, numbered across the rows.
    pub struct Header2x08 {
        symbol: "Connector_Generic:Conn_02x08_Odd_Even",
        footprint: "Connector_PinHeader_2.54mm:PinHeader_2x08_P2.54mm_Vertical",
        value: param,
        fields: {
            "MFR_PN" => "Sullins PEC08DAAN", "DigiKey" => "35-PEC08DAAN-ND", "Assembly" => "tht",
        },
        spice: excluded,
    }
}

kicad_part! {
    /// Two switches, between 1 and 4, and 2 and 3.
    pub struct DipSwitch {
        symbol: "Switch:SW_DIP_x02",
        footprint: "Button_Switch_THT:SW_DIP_SPSTx02_Slide_9.78x7.26mm_W7.62mm_P2.54mm",
        value: "MODE",
        fields: {
            "MFR_PN" => "CTS 206-2ST",
            "DigiKey" => "CT2062ST-ND",
            "LCSC" => "C5123700",
            "Assembly" => "tht",
        },
        spice: excluded,
    }
}

kicad_part! {
    /// Open, until somebody puts solder on it.
    pub struct SolderJumper {
        symbol: "Jumper:SolderJumper_2_Open",
        footprint: "Jumper:SolderJumper-2_P1.3mm_Open_RoundedPad1.0x1.5mm",
        value: param,
        spice: excluded,
    }
}

kicad_part! {
    pub struct TestPad {
        symbol: "Connector:TestPoint",
        footprint: "TestPoint:TestPoint_Pad_D1.5mm",
        spice: excluded,
        value: param,
    }
}

kicad_part! {
    /// For a node that more copper would disturb.
    pub struct SmallTestPad {
        symbol: "Connector:TestPoint",
        footprint: "TestPoint:TestPoint_Pad_D1.0mm",
        spice: excluded,
        value: param,
    }
}

kicad_part! {
    /// A hole, for the ground clip of a probe.
    pub struct TestHole {
        symbol: "Connector:TestPoint",
        footprint: "TestPoint:TestPoint_THTPad_D2.0mm_Drill1.0mm",
        spice: excluded,
        value: param,
    }
}

/// A part that a machine can solder, with its maker and order numbers.
fn ordered(part: impl Part, mfr_pn: &str, digikey: &str, lcsc: &str) -> impl Part {
    part.with_field("MFR_PN", mfr_pn)
        .with_field("DigiKey", digikey)
        .with_field("LCSC", lcsc)
        .with_field("Assembly", "smd")
}

/// Thick film, 1 %.
pub fn resistor(value: &str) -> impl Part + use<> {
    let (mfr_pn, digikey, lcsc) = match value {
        "33" => ("Yageo RC1206FR-0733RL", "311-33.0FRCT-ND", "C137308"),
        "100" => ("Yageo RC1206FR-07100RL", "311-100FRCT-ND", "C137392"),
        "10k" => ("Yageo RC1206FR-0710KL", "311-10.0KFRCT-ND", "C132649"),
        "1M" => ("Yageo RC1206FR-071ML", "311-1.00MFRCT-ND", "C108083"),
        other => panic!("no order number for a resistor of {other}"),
    };
    ordered(Resistor1206::new(value), mfr_pn, digikey, lcsc)
}

/// Thin film, 0.1 % and 25 ppm/K, where the accuracy of the converters depends on it. The original has the tolerance in the value.
pub fn precise_resistor(value: &str) -> impl Part + use<> {
    let (mfr_pn, digikey, lcsc) = match value {
        "10k" => ("Yageo RT1206BRD0710KL", "YAG2329CT-ND", "C136889"),
        "47k" => ("Yageo RT1206BRD0747KL", "YAG5078CT-ND", "C870758"),
        other => panic!("no order number for a precise resistor of {other}"),
    };
    let part = Resistor1206::new(value).with_value(format!("{value} 0.1%"));
    ordered(part, mfr_pn, digikey, lcsc)
}

/// Ceramic, X7R, to keep a voltage steady.
pub fn capacitor(value: &str) -> impl Part + use<> {
    let (mfr_pn, digikey, lcsc) = match value {
        "100nF" => ("Samsung CL31B104KBCNNNC", "1276-1017-1-ND", "C24497"),
        "1uF" => ("Samsung CL31B105KBHSNNE", "1276-3093-1-ND", "C1848"),
        other => panic!("no order number for a capacitor of {other}"),
    };
    ordered(Capacitor1206::new(value), mfr_pn, digikey, lcsc)
}

/// Ceramic, C0G, 5 %, for filters and the integrator: the value does not depend on the voltage.
pub fn c0g_capacitor(value: &str) -> impl Part + use<> {
    let (mfr_pn, digikey, lcsc) = match value {
        "1nF" => ("Yageo CC1206JRNPO9BN102", "311-1163-1-ND", "C113881"),
        "10nF" => ("Murata GRM3195C2A103JA01D", "490-6490-1-ND", "C97928"),
        other => panic!("no order number for a C0G capacitor of {other}"),
    };
    let part = Capacitor1206::new(value).with_value(format!("{value} C0G"));
    ordered(part, mfr_pn, digikey, lcsc)
}

/// Adds a part with pins 1 and 2, between `p1` and `p2`.
#[track_caller]
pub fn between(c: &mut CircuitBuilder, name: &str, part: impl Part, p1: Node, p2: Node) {
    c.instantiate_connected(Named(name, part), [("1", p1), ("2", p2)]);
}

/// Adds the place for a diode against static electricity. It is an option, which the kit of the original does not have.
#[track_caller]
pub fn esd_protection(c: &mut CircuitBuilder, name: &str, signal: Node, gnd: Node) {
    between(c, name, EsdDiode::new().dnp(), signal, gnd);
}

/// Adds a pad or a hole for a probe.
#[track_caller]
pub fn test_point(c: &mut CircuitBuilder, name: &str, part: impl Part, node: Node) {
    c.instantiate_connected(Named(name, part.exclude_from_bom()), [("1", node)]);
}
