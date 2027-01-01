//! Part types, generated from the KiCad libraries at compile time.
//!
//! The footprints of `Local_Library` are not in this repository (see `NOTICE`), so their pads are listed.
//! `symbols/` has the symbols that KiCad has not, or not with the numbers of these pads.
//!
//! The models in `models/parts.lib`, the tolerances and the `ratings` are for the simulations in `tests/`. Only the parts
//! of the PT100 and of the heater have them. The ratings are the maximum ratings of the datasheets that
//! `models/parts.lib` names. The models are written into the deck (`sim_model: inline`), as a browser has no files.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    kicad_part,
    parts::{Part, PartExt},
    spice::variation::Tolerance,
};

kicad_part! {
    /// The original does not say which ones they are. Usual ones of this size are for 0.1 W.
    pub struct Resistor0603 {
        symbol: "Device:R_Small",
        footprint: "Resistor_SMD:R_0603_1608Metric",
        value: param,
        ratings: { power: 0.1 },
    }
}

kicad_part! {
    /// 3 mm, with a flat top.
    pub struct Led3mm {
        symbol: "Device:LED_Small",
        footprint: "LED_THT:LED_D3.0mm_FlatTop",
        value: param,
        pins: { "1" => "k", "2" => "a" },
    }
}

kicad_part! {
    pub struct PushButton {
        symbol: "Switch:SW_Push",
        footprint: "Button_Switch_THT:SW_PUSH_6mm_H7.3mm",
        value: param,
    }
}

kicad_part! {
    /// The connector of the flat cable between the control board and the front panel, 10 contacts of 1 mm.
    pub struct PanelConnector {
        symbol: "Connector_Generic:Conn_01x10",
        footprint: "Local_Library:52808-1070",
        footprint_pads: ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        value: "Panel",
    }
}

kicad_part! {
    /// A module with an OLED display of 0.96" and an SSD1306. The names of the pins are from the notes in the
    /// original.
    pub struct OledModule {
        symbol: "Connector_Generic:Conn_01x04",
        footprint: "Local_Library:0.96_OLED",
        footprint_pads: ["1", "2", "3", "4"],
        value: "Display",
        pins: { "1" => "gnd", "2" => "vcc", "3" => "scl", "4" => "sda" },
    }
}

kicad_part! {
    /// A pad with a hole of 2.2 mm, for a wire.
    pub struct ScrewPad {
        symbol: "Connector_Generic:Conn_01x01",
        footprint: "Local_Library:Pad_D5mm_H2.2mm",
        footprint_pads: ["1"],
        value: "Conn_01x01",
        spice: excluded,
    }
}

kicad_part! {
    /// The trace of the heatbed, where the boards are connected. It is on no board, so it has no footprint.
    pub struct Heater {
        symbol: "Device:Heater",
        footprint: none,
        value: param,
    }
}

kicad_part! {
    /// For an M2.5 screw.
    pub struct MountingHole {
        symbol: "Mechanical:MountingHole",
        footprint: "MountingHole:MountingHole_2.5mm",
        value: "2.5mm",
    }
}

kicad_part! {
    pub struct Hole5mm {
        symbol: "Mechanical:MountingHole",
        footprint: "MountingHole:MountingHole_5mm",
        value: "5mm",
    }
}

kicad_part! {
    pub struct Fiducial {
        symbol: "Mechanical:Fiducial",
        footprint: "Fiducial:Fiducial_1mm_Mask2mm",
        value: "Fiducial",
    }
}

kicad_part! {
    pub struct Capacitor0603 {
        symbol: "Device:C_Small",
        footprint: "Capacitor_SMD:C_0603_1608Metric",
        value: param,
    }
}

kicad_part! {
    pub struct Inductor0603 {
        symbol: "Device:L",
        footprint: "Inductor_SMD:L_0603_1608Metric",
        value: param,
    }
}

kicad_part! {
    /// The value is its impedance at 100 MHz.
    pub struct FerriteBead0603 {
        symbol: "Device:FerriteBead_Small",
        footprint: "Inductor_SMD:L_0603_1608Metric",
        value: param,
    }
}

kicad_part! {
    pub struct Led0603 {
        symbol: "Device:LED_Small",
        footprint: "LED_SMD:LED_0603_1608Metric",
        value: param,
        pins: { "1" => "k", "2" => "a" },
    }
}

kicad_part! {
    pub struct Schottky {
        symbol: "Device:D_Schottky_Small",
        footprint: "Diode_SMD:D_SOD-123F",
        value: param,
        pins: { "1" => "k", "2" => "a" },
    }
}

kicad_part! {
    pub struct Zener {
        symbol: "Device:D_Zener_Small",
        footprint: "Diode_SMD:D_SOD-123F",
        value: param,
        pins: { "1" => "k", "2" => "a" },
    }
}

kicad_part! {
    /// Diotec: Schottky diode, 100 V, 3 A on average. The current is the repetitive peak.
    pub struct Skl310 {
        symbol: "Device:D_Schottky_Small",
        footprint: "Diode_SMD:D_SOD-123F",
        value: "SKL310",
        pins: { "1" => "k", "2" => "a" },
        sim_model: inline,
        sim: {
            library: "models/parts.lib",
            name: "SKL310_D",
            pins: { "1" => "K", "2" => "A" },
        },
        ratings: { voltage: 100, current: 10 },
    }
}

kicad_part! {
    /// Nexperia: Zener diode, 15 V.
    pub struct Bzt52hC15 {
        symbol: "Device:D_Zener_Small",
        footprint: "Diode_SMD:D_SOD-123F",
        value: "15V",
        pins: { "1" => "k", "2" => "a" },
        sim_model: inline,
        sim: {
            library: "models/parts.lib",
            name: "BZT52H_C15",
            pins: { "1" => "K", "2" => "A" },
        },
        ratings: { power: 0.375 },
        fields: { "Component" => "BZT52H-C15,115" },
    }
}

kicad_part! {
    /// The original has the symbol of the C8, which has the same pins and half the flash memory.
    pub struct Stm32f103cb {
        symbol: "MCU_ST_STM32F1:STM32F103CBTx",
        footprint: "Package_QFP:LQFP-48_7x7mm_P0.5mm",
        value: "STM32F103CBT6",
        pins: {
            "1" => "vbat", "2" => "pc13", "3" => "pc14", "4" => "pc15", "5" => "pd0", "6" => "pd1",
            "7" => "nrst", "8" => "vssa", "9" => "vdda", "10" => "pa0", "11" => "pa1", "12" => "pa2",
            "13" => "pa3", "14" => "pa4", "15" => "pa5", "16" => "pa6", "17" => "pa7", "18" => "pb0",
            "19" => "pb1", "20" => "pb2", "21" => "pb10", "22" => "pb11", "23" => "vss1", "24" => "vdd1",
            "25" => "pb12", "26" => "pb13", "27" => "pb14", "28" => "pb15", "29" => "pa8", "30" => "pa9",
            "31" => "pa10", "32" => "pa11", "33" => "pa12", "34" => "pa13", "35" => "vss2", "36" => "vdd2",
            "37" => "pa14", "38" => "pa15", "39" => "pb3", "40" => "pb4", "41" => "pb5", "42" => "pb6",
            "43" => "pb7", "44" => "boot0", "45" => "pb8", "46" => "pb9", "47" => "vss3", "48" => "vdd3",
        },
    }
}

kicad_part! {
    /// Pads 2 and 4 are the case.
    pub struct Crystal {
        symbol: "Device:Crystal_GND24_Small",
        footprint: "Crystal:Crystal_SMD_3225-4Pin_3.2x2.5mm",
        value: "8MHz",
        pins: { "1" => "x1", "2" => "case1", "3" => "x2", "4" => "case2" },
        fields: { "Component" => "ECS-80-18-33-JGN-TR" },
    }
}

kicad_part! {
    pub struct ResetButton {
        symbol: "Switch:SW_Push",
        footprint: "Button_Switch_SMD:SW_SPST_B3U-1000P",
        value: "Reset",
        fields: { "Component" => "B3U-1000PM" },
    }
}

kicad_part! {
    pub struct SwdHeader {
        symbol: "Connector_Generic:Conn_01x06",
        footprint: "Connector_PinHeader_2.54mm:PinHeader_1x06_P2.54mm_Vertical",
        value: "SWD",
    }
}

kicad_part! {
    /// Two rows, numbered in zigzag.
    pub struct AuxHeader {
        symbol: "Connector_Generic:Conn_01x10",
        footprint: "Connector_PinHeader_2.54mm:PinHeader_2x05_P2.54mm_Vertical",
        value: "Aux",
    }
}

kicad_part! {
    pub struct TestPoint {
        symbol: "Connector:TestPoint_Small",
        footprint: "TestPoint:TestPoint_Pad_D1.0mm",
        value: "TestPoint_Small",
        spice: excluded,
    }
}

kicad_part! {
    /// A narrow piece of copper, 0.2 mm, between two nets.
    pub struct NetTie {
        symbol: "Device:NetTie_2",
        footprint: "Local_Library:NetTie-2_SMD_Pad0.2mm",
        footprint_pads: ["1", "2"],
        value: "NetTie_2",
        sim_model: inline,
        sim: {
            library: "models/parts.lib",
            name: "NET_TIE",
            pins: { "1" => "a", "2" => "b" },
        },
    }
}

kicad_part! {
    /// For a plug of 6.5 mm with a pin of 2 mm, which is positive.
    pub struct SupplyJack {
        symbol: "Connector:Barrel_Jack_MountingPin",
        footprint: "Local_Library:BarrelJack_CUI_PJ-063AH_Horizontal",
        footprint_pads: ["1", "2", "MP"],
        value: "6.5/2mm",
        pins: { "1" => "tip", "2" => "sleeve", "MP" => "mount" },
        fields: { "Component" => "PJ-063AH" },
    }
}

kicad_part! {
    /// A holder with a fuse of 5 mm x 20 mm.
    pub struct Fuse {
        symbol: "Device:Fuse_Small",
        footprint: "Fuse:Fuseholder_Cylinder-5x20mm_Schurter_0031_8201_Horizontal_Open",
        value: "10A",
    }
}

kicad_part! {
    pub struct Polyfuse {
        symbol: "Device:Polyfuse_Small",
        footprint: "Local_Library:MINISMDCx",
        footprint_pads: ["1", "2"],
        value: "500mA",
        fields: { "Component" => "650-MINISMDC050F-2" },
    }
}

kicad_part! {
    /// The switch is on the front panel. The board has the pads for its wires.
    pub struct PowerSwitch {
        symbol: "Switch:SW_SPST",
        footprint: "Local_Library:SwitchWireRelief",
        footprint_pads: ["1", "2"],
        value: "Power",
        fields: { "Component" => "MTS-1" },
    }
}

kicad_part! {
    /// TI: step-down converter, 1 A.
    pub struct Lmr38010 {
        symbol: "Reflow_Hot_Plate:LMR38010SDDAR",
        footprint: "Package_SO:TI_SO-PowerPAD-8_ThermalVias",
        symbol_dir: "symbols",
        pins: {
            "1" => "gnd", "2" => "en", "3" => "vin", "4" => "rt", "5" => "fb", "6" => "pg", "7" => "boot",
            "8" => "sw", "9" => "ep",
        },
    }
}

kicad_part! {
    pub struct BuckInductor {
        symbol: "Device:L",
        footprint: "Local_Library:SRN6028Cx",
        footprint_pads: ["1", "2"],
        value: "15u",
        fields: { "Component" => "SRN6028C-150M" },
    }
}

kicad_part! {
    /// TI: linear regulator, 3.3 V and 1 A. The original has the symbol of the AMS1117-3.3, with the same pins.
    pub struct Tlv76133 {
        symbol: "Regulator_Linear:TLV76133DCY",
        footprint: "Package_TO_SOT_SMD:SOT-223-3_TabPin2",
        value: "TLV76133DCYR",
        pins: { "1" => "gnd", "2" => "out", "3" => "vin" },
    }
}

kicad_part! {
    /// USB-C, USB 2.0 only. The pins are the contacts (`A1` to `B12`) and `shield`. The footprint of the original names
    /// the pad of the shield `S1`, and KiCad's symbol `SH`.
    pub struct UsbC {
        symbol: "Connector:USB_C_Receptacle_USB2.0_16P",
        footprint: "Local_Library:USB4105-GF-A",
        footprint_pads: [
            "A1", "A4", "A5", "A6", "A7", "A8", "A9", "A12", "B1", "B4", "B5", "B6", "B7", "B8", "B9", "B12",
            "S1",
        ],
        pads: { "SH" => "S1" },
        value: "USB_C",
        pins: { "SH" => "shield" },
        fields: { "Component" => "USB4105-GF-A" },
    }
}

kicad_part! {
    /// ESD protection. Pins 1 and 6 are one line, 3 and 4 the other.
    pub struct Usblc6 {
        symbol: "Power_Protection:USBLC6-2SC6",
        footprint: "Package_TO_SOT_SMD:SOT-23-6",
        pins: {
            "1" => "io1_in", "6" => "io1_out", "3" => "io2_in", "4" => "io2_out", "2" => "gnd", "5" => "vbus",
        },
    }
}

kicad_part! {
    /// JST XH, 3 contacts.
    pub struct RtdConnector {
        symbol: "Connector_Generic:Conn_01x03",
        footprint: "Connector_JST:JST_XH_B3B-XH-A_1x03_P2.50mm_Vertical",
        value: "RTD",
        fields: { "Component" => "B3B-XH-A (LF)(SN)" },
        spice: excluded,
    }
}

kicad_part! {
    /// JST XH, 2 contacts.
    pub struct ThermocoupleConnector {
        symbol: "Connector_Generic:Conn_01x02",
        footprint: "Connector_JST:JST_XH_B2B-XH-A_1x02_P2.50mm_Vertical",
        value: "TC",
        fields: { "Component" => "B2B-XH-A (LF)(SN)" },
    }
}

kicad_part! {
    /// Analog Devices: converter for a thermocouple of type K.
    pub struct Max6675 {
        symbol: "Reflow_Hot_Plate:MAX6675",
        footprint: "Package_SO:SOIC-8_3.9x4.9mm_P1.27mm",
        symbol_dir: "symbols",
        pins: {
            "1" => "gnd", "2" => "t_neg", "3" => "t_pos", "4" => "vcc", "5" => "sck", "6" => "cs", "7" => "so",
            "8" => "nc",
        },
    }
}

kicad_part! {
    /// Microchip: instrumentation amplifier. The version `-005` is for gains from 5.
    pub struct Mcp6n11 {
        symbol: "Reflow_Hot_Plate:MCP6N11",
        footprint: "Package_SO:SOIC-8_3.9x4.9mm_P1.27mm",
        symbol_dir: "symbols",
        value: "MCP6N11T-005E",
        pins: {
            "1" => "vfg", "2" => "in_n", "3" => "in_p", "4" => "vss", "5" => "vref", "6" => "out", "7" => "vdd",
            "8" => "en",
        },
        sim_model: inline,
        sim: {
            library: "models/parts.lib",
            name: "MCP6N11_005",
            pins: { "3" => "inp", "2" => "inn", "1" => "fg", "5" => "ref", "6" => "out", "7" => "vp", "4" => "vn" },
            params: { "vos" => "0", "gain_error" => "0", "swing" => "25m" },
            ignored: ["8"],
        },
    }
}

kicad_part! {
    pub struct Mcp6001 {
        symbol: "Amplifier_Operational:MCP6001-OT",
        footprint: "Package_TO_SOT_SMD:SOT-23-5",
        value: "MCP6001T",
        pins: { "1" => "out", "2" => "vss", "3" => "in_p", "4" => "in_n", "5" => "vdd" },
        sim_model: inline,
        sim: {
            library: "models/parts.lib",
            name: "MCP6001_AMP",
            pins: { "3" => "inp", "4" => "inn", "5" => "vp", "2" => "vn", "1" => "out" },
            params: { "vos" => "0", "swing" => "25m" },
        },
    }
}

kicad_part! {
    pub struct Mosfet2n7002 {
        symbol: "Transistor_FET:2N7002",
        footprint: "Package_TO_SOT_SMD:SOT-23",
        value: "2N7002A",
        pins: { "1" => "g", "2" => "s", "3" => "d" },
    }
}

kicad_part! {
    /// Infineon: 60 V, 79 A.
    /// The current is that for a case at 100 °C, the power that for a case at 25 °C.
    pub struct Irf1018e {
        symbol: "Transistor_FET:Q_NMOS_GDS",
        footprint: "Package_TO_SOT_SMD:TO-263-2",
        value: "IRF1018ESTRLPBF",
        pins: { "1" => "g", "2" => "d", "3" => "s" },
        sim_model: inline,
        sim: {
            library: "models/parts.lib",
            name: "IRF1018E_NMOS",
            pins: { "1" => "g", "2" => "d", "3" => "s" },
            params: { "vto" => "3.88", "rd" => "4.6m" },
        },
        ratings: { power: 110, voltage: 60, rms_current: 56 },
    }
}

kicad_part! {
    /// Toshiba. The symbol is that of the TLP185 with the same pins, as in the original.
    pub struct Tlp183 {
        symbol: "Isolator:TLP185",
        footprint: "Local_Library:SOIC-4_4.55x3.7mm_P2.54mm",
        footprint_pads: ["1", "3", "4", "6"],
        value: "TLP183",
        pins: { "1" => "a", "3" => "k", "4" => "e", "6" => "c" },
        sim_model: inline,
        sim: {
            library: "models/parts.lib",
            name: "TLP183_OPTO",
            pins: { "1" => "a", "3" => "k", "6" => "c", "4" => "e" },
            params: { "ctr" => "2" },
        },
        ratings: { power: 0.2, voltage: 80, current: 0.05 },
    }
}

kicad_part! {
    /// CUI CMI-9605IC-0380T: with an oscillator inside, for DC. The original has the symbol of its maker,
    /// which is not in this repository.
    pub struct Buzzer {
        symbol: "Device:Buzzer",
        footprint: "Local_Library:CMI-9605IC-0380T",
        footprint_pads: ["1", "2"],
        value: "Buzzer",
        pins: { "1" => "pos", "2" => "neg" },
    }
}

kicad_part! {
    /// As [`ScrewPad`], with vias around the hole.
    pub struct ScrewPadVia {
        symbol: "Connector_Generic:Conn_01x01",
        footprint: "Local_Library:Pad_D5mm_H2.2mm_Via",
        footprint_pads: ["1"],
        value: "Conn_01x01",
        spice: excluded,
    }
}

kicad_part! {
    /// For the MOSFET of the heater. Its two pins are not connected.
    pub struct Heatsink {
        symbol: "Mechanical:Heatsink_Pad_2Pin",
        footprint: "Local_Library:217-36CTx6",
        footprint_pads: ["1", "2"],
        value: "217-36CTE6",
    }
}

/// The part with its order number, in the field that the original has for it.
pub fn ordered<P: Part>(part: P, component: &str) -> impl Part<Pins = P::Pins> {
    part.with_field("Component", component)
}

/// A resistor of 1 %. The original gives no tolerance for the others.
pub fn precise(value: &str) -> impl Part<Pins = Resistor0603Nodes> + 'static {
    Resistor0603::new(value)
        .with_field("Tolerance", "1%")
        .with_tolerance(Tolerance::percent(1.0))
}

/// The instrumentation amplifier with the limits of its datasheet for the offset and the gain.
pub fn instrumentation_amplifier() -> impl Part<Pins = Mcp6n11Nodes> {
    Mcp6n11::new()
        .with_param_tolerance("vos", Tolerance::absolute(-0.85e-3, 0.85e-3))
        .with_param_tolerance("gain_error", Tolerance::absolute(-0.01, 0.01))
}

/// The amplifier of the filter with the limits of its datasheet for the offset.
pub fn filter_amplifier() -> impl Part<Pins = Mcp6001Nodes> {
    Mcp6001::new().with_param_tolerance("vos", Tolerance::absolute(-4.5e-3, 4.5e-3))
}

/// Adds a part of two pins from `p1` to `p2`.
#[track_caller]
pub fn between(c: &mut CircuitBuilder, name: &str, part: impl Part + 'static, p1: Node, p2: Node) {
    let part = c.instantiate_part(Named(name, part));
    c.connect(part["1"], p1);
    c.connect(part["2"], p2);
}

/// Adds a diode of any type from `a` to `k`.
#[track_caller]
pub fn diode(c: &mut CircuitBuilder, name: &str, part: impl Part + 'static, a: Node, k: Node) {
    let part = c.instantiate_part(Named(name, part));
    c.connect(part["a"], a);
    c.connect(part["k"], k);
}

/// Adds a bare pad on the net of `node`, to measure there.
#[track_caller]
pub fn test_point(c: &mut CircuitBuilder, name: &str, node: Node) {
    let point = c.instantiate_part(Named(name, TestPoint::new().exclude_from_bom()));
    c.connect(point.p1, node);
}
