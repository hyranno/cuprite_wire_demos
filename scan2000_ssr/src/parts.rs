//! Part types, generated from the KiCad libraries at compile time.
//!
//! The fields are those of the original, for its bill of materials: `MFN` is the manufacturer and `PN` the order number.
//! `Config` is `do not fit` for what the original leaves unmounted without the DNP flag of KiCad.
//!
//! The footprints of the terminal blocks are not in this repository, so their pads are listed (see `NOTICE`).
//! `symbols/` has a symbol for the logo and the fiducials: those of KiCad 10 are marked as not in the bill of materials, and
//! the logo as not on the board, where the original has them without these marks.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    kicad_part,
    parts::{Part, PartExt},
};

kicad_part! {
    pub struct Resistor330 {
        symbol: "Device:R",
        footprint: "Resistor_SMD:R_0603_1608Metric",
        value: "330R",
        fields: { "MFN" => "Vishay", "PN" => "CRCW0603330RJNEA" },
    }
}

kicad_part! {
    pub struct Resistor10k {
        symbol: "Device:R",
        footprint: "Resistor_SMD:R_0603_1608Metric",
        value: "10k",
        fields: { "MFN" => "Vishay", "PN" => "CRCW060310K0JNEA" },
    }
}

kicad_part! {
    pub struct Resistor33k {
        symbol: "Device:R",
        footprint: "Resistor_SMD:R_0603_1608Metric",
        value: "33k",
        fields: { "MFN" => "Yageo", "PN" => "AC0603FR-1333KL" },
    }
}

kicad_part! {
    pub struct Resistor100 {
        symbol: "Device:R",
        footprint: "Resistor_SMD:R_0603_1608Metric",
        value: "100R",
        fields: { "MFN" => "Yageo", "PN" => "AC0603FR-10100RL" },
    }
}

kicad_part! {
    /// Between the two terminals of a channel, to measure a current with it. Not fitted: it shorts the channel.
    pub struct OptionalShunt {
        symbol: "Device:R",
        footprint: "Resistor_SMD:R_2512_6332Metric",
        value: "2m",
        fields: {
            "MFN" => "TT Electronics",
            "PN" => "ULRB1-2512-R002-F-LF-SLT",
            "Config" => "do not fit",
        },
        spice: excluded,
    }
}

kicad_part! {
    pub struct Capacitor100n {
        symbol: "Device:C",
        footprint: "Capacitor_SMD:C_0603_1608Metric",
        value: "100n",
        fields: { "MFN" => "TDK", "PN" => "CGA3E2X7R1H104K080AA" },
    }
}

kicad_part! {
    pub struct Capacitor1u {
        symbol: "Device:C",
        footprint: "Capacitor_SMD:C_0805_2012Metric",
        value: "1u",
        fields: { "MFN" => "TDK", "PN" => "CGA4J3X7R1H105M125AB" },
    }
}

kicad_part! {
    pub struct Capacitor10u {
        symbol: "Device:C",
        footprint: "Capacitor_SMD:C_0805_2012Metric",
        value: "10u",
        fields: { "MFN" => "TDK", "PN" => "CGA4J1X7R0J106M125AC" },
    }
}

kicad_part! {
    /// Aluminium electrolytic. Pin 1 is positive.
    pub struct Electrolytic10u {
        symbol: "Device:C_Polarized",
        footprint: "Capacitor_THT:CP_Radial_D6.3mm_P2.50mm",
        value: "10u",
        fields: { "MFN" => "Rubycon", "PN" => "100YXM10MEFR6" },
    }
}

kicad_part! {
    pub struct D1n4448 {
        symbol: "Device:D",
        footprint: "Diode_SMD:D_SOD-123",
        value: "1N4448WQ-7-F",
        pins: { "1" => "k", "2" => "a" },
        fields: { "MFN" => "Diodes Inc.", "PN" => "1N4448WQ-7-F" },
    }
}

kicad_part! {
    pub struct GreenLed {
        symbol: "Device:LED",
        footprint: "LED_SMD:LED_0603_1608Metric",
        value: "Green",
        pins: { "1" => "k", "2" => "a" },
        fields: { "MFN" => "Kingbright", "PN" => "APT1608SGC" },
    }
}

kicad_part! {
    /// Photorelay, 200 V and 0.7 A. Its output is two MOSFETs in series: it blocks and conducts in both directions, and the
    /// two drains can be swapped.
    ///
    /// The symbol is that of another type with the same pins (datasheet Rev.4.0.A: 1 anode, 2 cathode, 3 and 4 drains).
    pub struct Tlp3558a {
        symbol: "Relay_SolidState:TLP222A",
        footprint: "Package_DIP:DIP-4_W7.62mm",
        value: "TLP3558A",
        pins: { "1" => "anode", "2" => "cathode", "3" => "drain1", "4" => "drain2" },
        fields: { "MFN" => "Toshiba", "PN" => "TLP3558A(F" },
        sim: {
            library: "models/parts.lib",
            name: "TLP3558A_RELAY",
            pins: { "1" => "a", "2" => "k", "3" => "d1", "4" => "d2" },
            params: {
                "dvf" => "0", "ron" => "0.9", "leak" => "1", "ton" => "0.13m", "toff" => "0.14m",
            },
        },
    }
}

kicad_part! {
    /// Four buffers with an enable each. Its inputs stand 5 V with a supply of 3.3 V.
    pub struct Lvc125 {
        symbol: "74xx:74LVC125",
        footprint: "Package_SO:TSSOP-14_4.4x5mm_P0.65mm",
        value: "74LVC125",
        pins: { "7" => "gnd", "14" => "vcc" },
        unit_pins: { "1" => "disable", "2" => "input", "3" => "output" },
        fields: { "MFN" => "NXP", "PN" => "74LVC125APW-Q100J" },
        sim: [
            {
                library: "models/parts.lib",
                name: "LVC125_BUFFER",
                pins: { "1" => "oe_n", "2" => "a", "3" => "y", "14" => "vcc", "7" => "gnd" },
                suffix: "A",
            },
            {
                library: "models/parts.lib",
                name: "LVC125_BUFFER",
                pins: { "4" => "oe_n", "5" => "a", "6" => "y", "14" => "vcc", "7" => "gnd" },
                suffix: "B",
            },
            {
                library: "models/parts.lib",
                name: "LVC125_BUFFER",
                pins: { "10" => "oe_n", "9" => "a", "8" => "y", "14" => "vcc", "7" => "gnd" },
                suffix: "C",
            },
            {
                library: "models/parts.lib",
                name: "LVC125_BUFFER",
                pins: { "13" => "oe_n", "12" => "a", "11" => "y", "14" => "vcc", "7" => "gnd" },
                suffix: "D",
            },
        ],
    }
}

kicad_part! {
    /// The pins for the channels are in `src/fpga.rs`, by their numbers.
    pub struct Ice40hx1k {
        symbol: "FPGA_Lattice:ICE40HX1K-TQ144",
        footprint: "Package_QFP:TQFP-144_20x20mm_P0.5mm",
        value: "ICE40HX1K-TQ144",
        fields: { "MFN" => "Lattice Semiconductor Corporation", "PN" => "ICE40HX1K-TQ144" },
    }
}

kicad_part! {
    pub struct Oscillator16MHz {
        symbol: "Oscillator:ASDMB-xxxMHz",
        footprint: "Oscillator:Oscillator_SMD_Abracon_ASDMB-4Pin_2.5x2.0mm",
        value: "ASDAIG-16.000MHZ-C-S-T",
        ref_prefix: "U",
        pins: { "1" => "standby_n", "2" => "gnd", "3" => "out", "4" => "vdd" },
        fields: { "MFN" => "Abracon", "PN" => "ASDAIG-16.000MHZ-C-S-T" },
    }
}

kicad_part! {
    /// Flash memory, 16 Mbit, in the narrow package (`SN` in the order number).
    pub struct W25q16 {
        symbol: "Memory_Flash:W25Q16JVSS",
        footprint: "Package_SO:SOIC-8_3.9x4.9mm_P1.27mm",
        value: "W25Q16JVS",
        pins: {
            "1" => "cs_n", "2" => "data_out", "3" => "io2", "4" => "gnd",
            "5" => "data_in", "6" => "clk", "7" => "io3", "8" => "vcc",
        },
        fields: { "MFN" => "Winbond", "PN" => "W25Q16JVSNIQ" },
    }
}

kicad_part! {
    /// Regulator for 3.3 V. The symbol is that of another type with the same pins (datasheet of the LDK130, table 1).
    pub struct Ldk130m33 {
        symbol: "Regulator_Linear:TPS73018DBV",
        footprint: "Package_TO_SOT_SMD:SOT-23-5",
        value: "LDK130M33RY",
        pins: { "1" => "input", "2" => "gnd", "3" => "enable", "4" => "bypass", "5" => "output" },
        fields: { "MFN" => "STMicroelectronics", "PN" => "LDK130M33RY" },
    }
}

kicad_part! {
    /// Regulator for 1.2 V. The symbol is that of another type with the same pins (datasheet of the TLV713P-Q1, page 3).
    pub struct Tlv71312 {
        symbol: "Regulator_Linear:MIC5365-3.3YD5",
        footprint: "Package_TO_SOT_SMD:SOT-23-5",
        value: "TLV71312PQDBVRQ1",
        pins: { "1" => "input", "2" => "gnd", "3" => "enable", "4" => "nc", "5" => "output" },
        fields: { "MFN" => "Texas Instruments", "PN" => "TLV71312PQDBVRQ1" },
    }
}

kicad_part! {
    /// To the multimeter: two rows of 16 contacts, `a1` to `b16`.
    pub struct SlotConnector {
        symbol: "Connector_Generic:Conn_02x16_Row_Letter_First",
        footprint: "Connector_DIN:DIN41612_B2_2x16_Male_Horizontal_THT",
        value: "Conn_02x16_Row_Letter_First",
        fields: { "MFN" => "Molex", "PN" => "85050-0000" },
    }
}

kicad_part! {
    /// For a programmer of the flash memory.
    pub struct ProgrammingHeader {
        symbol: "Connector_Generic:Conn_02x05_Odd_Even",
        footprint: "Connector_IDC:IDC-Header_2x05_P2.54mm_Vertical",
        value: "Conn_02x05_Odd_Even",
        pins: {
            "1" => "v3v3", "2" => "gnd", "3" => "nc3", "4" => "nc4", "5" => "cdone",
            "6" => "creset_n", "7" => "sdi", "8" => "sdo", "9" => "sck", "10" => "cs_n",
        },
        fields: { "MFN" => "Samtec", "PN" => "TST-105-01-G-D" },
    }
}

kicad_part! {
    pub struct Terminal1x10 {
        symbol: "Connector:Screw_Terminal_01x10",
        footprint: "Custom_footprints_project:TerminalBlock_Phoenix_SMKDSN-1,5-10-5.08_1x10_P5.08mm_Horizontal",
        footprint_pads: ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        value: "Screw_Terminal_01x10",
        fields: { "MFN" => "Phoenix Contact", "PN" => "1869295" },
        spice: excluded,
    }
}

kicad_part! {
    pub struct Terminal1x02 {
        symbol: "Connector:Screw_Terminal_01x02",
        footprint: "Custom_footprints_project:TerminalBlock_Phoenix_SMKDSN-1,5-2-5.08_1x02_P5.08mm_Horizontal",
        footprint_pads: ["1", "2"],
        value: "Screw_Terminal_01x02",
        fields: { "MFN" => "Phoenix Contact", "PN" => "1869211" },
        spice: excluded,
    }
}

kicad_part! {
    pub struct SolderJumper2 {
        symbol: "Jumper:SolderJumper_2_Open",
        footprint: "Jumper:SolderJumper-2_P1.3mm_Open_Pad1.0x1.5mm",
        value: "SolderJumper_2_Open",
        fields: { "Config" => "do not fit" },
    }
}

kicad_part! {
    pub struct SolderJumper3 {
        symbol: "Jumper:SolderJumper_3_Open",
        footprint: "Jumper:SolderJumper-3_P1.3mm_Open_Pad1.0x1.5mm",
        value: "SolderJumper_3_Open",
        pins: { "1" => "a", "2" => "common", "3" => "b" },
        fields: { "Config" => "do not fit" },
    }
}

kicad_part! {
    /// A loop for a probe, only for debugging: see [`test_point`].
    pub struct TestPoint {
        symbol: "Connector:TestPoint",
        footprint: "TestPoint:TestPoint_Loop_D2.60mm_Drill1.6mm_Beaded",
        value: "TestPoint",
        fields: { "MFN" => "Keystone" },
    }
}

kicad_part! {
    pub struct Fiducial {
        symbol: "SCAN2000:Marking",
        symbol_dir: "symbols",
        footprint: "Fiducial:Fiducial_0.5mm_Mask1mm",
        value: "Fiducial",
        ref_prefix: "FID",
    }
}

kicad_part! {
    pub struct OpenHardwareLogo {
        symbol: "SCAN2000:Marking",
        symbol_dir: "symbols",
        footprint: "Symbol:OSHW-Logo_7.5x8mm_SilkScreen",
        value: "Logo_Open_Hardware_Small",
        ref_prefix: "LOGO",
    }
}

/// Adds a part with pins 1 and 2, between `p1` and `p2`.
#[track_caller]
pub fn between(c: &mut CircuitBuilder, name: &str, part: impl Part, p1: Node, p2: Node) {
    let part: Box<dyn Part> = Box::new(part);
    let part = c.instantiate_part(Named(name, part));
    c.connect(part["1"], p1);
    c.connect(part["2"], p2);
}

/// Adds a test point, which is not mounted. The order number tells the color of its bead.
#[track_caller]
pub fn test_point(c: &mut CircuitBuilder, name: &str, number: &str, node: Node) {
    let part = TestPoint::new().with_field("PN", number).dnp();
    let point = c.instantiate_part(Named(name, part));
    c.connect(point.p1, node);
}
