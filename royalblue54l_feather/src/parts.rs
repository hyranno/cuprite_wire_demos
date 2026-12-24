//! Part types, generated from the KiCad libraries at compile time.
//!
//! The symbols are those of the original schematic. The passives are 0402 and 0603, each declared
//! with its own footprint so that the pads are checked when compiling.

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
    pub struct Capacitor0603 {
        symbol: "Device:C_Small",
        footprint: "Capacitor_SMD:C_0603_1608Metric",
        value: param,
    }
}

kicad_part! {
    pub struct Inductor0603 {
        symbol: "Device:L_Small",
        footprint: "Inductor_SMD:L_0603_1608Metric",
        value: param,
    }
}

kicad_part! {
    /// RGB LED with a common anode.
    pub struct RgbLed {
        symbol: "Device:LED_ARGB",
        footprint: "LED_SMD:LED_Wurth_150044M155260",
        pins: { "1" => "anode", "2" => "red", "3" => "green", "4" => "blue" },
        fields: { "LCSC" => "C404280" },
    }
}

kicad_part! {
    /// Solder jumper that is closed as made; cut it to measure the current through it.
    pub struct ClosedJumper {
        symbol: "Jumper:SolderJumper_2_Bridged",
        footprint: "Jumper:SolderJumper-2_P1.3mm_Bridged_RoundedPad1.0x1.5mm",
    }
}

kicad_part! {
    /// Nordic nPM1300: battery charger, two buck converters, two load switches / LDOs, LED drivers.
    ///
    /// The pins have the names of the datasheet, in lower case.
    pub struct Npm1300 {
        symbol: "nordic-lib-kicad-npm:nPM1300-QEXX",
        footprint: "Package_DFN_QFN:QFN-32-1EP_5x5mm_P0.5mm_EP3.6x3.6mm_ThermalVias",
        symbol_dir: "libs/nordic-lib-kicad/symbols",
        pins: {
            "1" => "vout1", "2" => "pvss1", "3" => "sw1", "4" => "pvdd",
            "5" => "sw2", "6" => "pvss2", "7" => "gpio0", "8" => "gpio1",
            "9" => "gpio2", "10" => "gpio3", "11" => "gpio4", "12" => "vddio",
            "13" => "sda", "14" => "scl", "15" => "shphld", "16" => "vset2",
            "17" => "vset1", "18" => "ntc", "19" => "vbat", "20" => "vsys",
            "21" => "vbus", "22" => "vbusout", "23" => "cc1", "24" => "cc2",
            "25" => "led0", "26" => "led1", "27" => "led2", "28" => "lsin1",
            "29" => "lsout1", "30" => "lsin2", "31" => "lsout2", "32" => "vout2",
            "33" => "avss",
        },
        fields: { "LCSC" => "C7466043" },
    }
}

kicad_part! {
    /// Nordic nRF52833, QFN40: the debugger. Its symbol gives no pin a type, so ERC knows nothing of them.
    pub struct Nrf52833 {
        symbol: "nordic-lib-kicad-nrf52:nRF52833-QDXX",
        footprint: "Package_DFN_QFN:QFN-40-1EP_5x5mm_P0.4mm_EP3.6x3.6mm_ThermalVias",
        symbol_dir: "libs/nordic-lib-kicad/symbols",
        pins: {
            "1" => "dec1", "2" => "p0_00", "3" => "p0_01", "4" => "p0_04",
            "5" => "p0_05", "6" => "p1_09", "7" => "p0_11", "8" => "vdd1",
            "9" => "vddh", "10" => "vbus", "11" => "decusb", "12" => "usb_dm",
            "13" => "usb_dp", "14" => "p0_15", "15" => "p0_17", "16" => "p0_18_reset",
            "17" => "p0_20", "18" => "vdd2", "19" => "swdio", "20" => "swdclk",
            "21" => "dec5", "22" => "p0_09", "23" => "p0_10", "24" => "ant",
            "25" => "vss_pa", "26" => "dec6", "27" => "dec3", "28" => "xc1",
            "29" => "xc2", "30" => "vdd3", "31" => "p0_03", "32" => "p0_02",
            "33" => "p0_28", "34" => "p0_29", "35" => "p0_30", "36" => "p0_31",
            "37" => "vss", "38" => "dec4", "39" => "dcc", "40" => "vdd4",
            "41" => "vss_ep",
        },
        fields: { "LCSC" => "C2895249" },
    }
}

kicad_part! {
    /// 32 MHz crystal; pads 2 and 4 are the case.
    pub struct Crystal32MHz {
        symbol: "Device:Crystal_GND24_Small",
        footprint: "Crystal:Crystal_SMD_2016-4Pin_2.0x1.6mm",
        value: "32MHz",
        pins: { "1" => "x1", "2" => "case1", "3" => "x2", "4" => "case2" },
        fields: { "LCSC" => "C2682773" },
    }
}

kicad_part! {
    /// Bidirectional level shifter of 6 channels, `a1` to `a6` (supply `vcca`) and `b1` to `b6` (`vccb`).
    pub struct Txb0106 {
        symbol: "Logic_LevelTranslator:TXB0106RGY",
        footprint: "Package_DFN_QFN:Texas_RGY_R-PVQFN-N16_EP2.05x2.55mm",
        pins: {
            "1" => "a1", "2" => "vcca", "3" => "a2", "4" => "a3", "5" => "a4", "6" => "a5",
            "7" => "a6", "8" => "oe", "9" => "gnd", "10" => "b6", "11" => "b5", "12" => "b4",
            "13" => "b3", "14" => "b2", "15" => "vccb", "16" => "b1", "17" => "ep",
        },
        fields: { "LCSC" => "C2652978" },
    }
}

kicad_part! {
    /// USB-C receptacle, USB 2.0 only. The pins are the contacts (`A1` to `B12`) and `shield`.
    pub struct UsbC {
        symbol: "Connector:USB_C_Receptacle_USB2.0_16P",
        footprint: "Connector_USB:USB_C_Receptacle_HRO_TYPE-C-31-M-12",
        pins: { "SH" => "shield" },
        fields: { "LCSC" => "C165948" },
    }
}

kicad_part! {
    /// ESD protection of 3 lines and VBUS.
    pub struct Tpd3e001 {
        symbol: "Power_Protection:TPD3E001DRLR",
        footprint: "Package_TO_SOT_SMD:SOT-553",
        pins: { "1" => "io1", "2" => "io2", "3" => "gnd", "4" => "io3", "5" => "vcc" },
        fields: { "LCSC" => "C2999113" },
    }
}

kicad_part! {
    /// Pads for a Tag-Connect TC2030-NL cable. Nothing is mounted: use it with `dnp()`.
    pub struct TagConnectSwd {
        symbol: "Connector:Conn_ARM_SWD_TagConnect_TC2030-NL",
        footprint: "Connector:Tag-Connect_TC2030-IDC-NL_2x03_P1.27mm_Vertical",
        pins: {
            "1" => "vcc", "2" => "swdio", "3" => "reset", "4" => "swclk", "5" => "gnd", "6" => "swo",
        },
    }
}

kicad_part! {
    /// A bare pad. Nothing is mounted: use it with `dnp()`.
    pub struct TestPoint {
        symbol: "Connector:TestPoint_Small",
        footprint: "TestPoint:TestPoint_Pad_D1.5mm",
        value: "TestPoint",
    }
}

/// Adds a test point to the net of `node`.
pub fn test_point(c: &mut CircuitBuilder, name: &str, node: Node) {
    let point = c.instantiate_part(Named(name, TestPoint::new().dnp()));
    c.connect(point["1"], node);
}

/// The part with its LCSC order number, as in the original schematic.
pub fn lcsc(part: impl Part, number: &str) -> impl Part {
    part.with_field("LCSC", number)
}
