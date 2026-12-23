//! Part types, generated from the KiCad libraries at compile time.
//!
//! The symbols are those of the original schematic. The passives are 0402 and 0603, each declared
//! with its own footprint so that the pads are checked when compiling.

use cuprite_wire::{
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

/// The part with its LCSC order number, as in the original schematic.
pub fn lcsc(part: impl Part, number: &str) -> impl Part {
    part.with_field("LCSC", number)
}
