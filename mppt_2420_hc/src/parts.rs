//! Part types, generated from the KiCad libraries at compile time.
//!
//! The fields are those of the original, for its bill of materials: `any` as the manufacturer means that it does not matter.
//! `Config` is the variant of the board that has the part: see [`CAN`], [`HV_SUPPLY`] and [`INFO`].
//!
//! Most footprints of the library `LibreSolar` are not in this repository, so their pads are listed (see `NOTICE`).
//! `symbols/` has the symbols that KiCad has not.
//!
//! `sim` names the models for the simulations, in `models/parts.lib`. `ratings` are what the parts stand: from the datasheets,
//! at 25 °C of the ambient, but for the MOSFETs at 25 °C of the case. Resistors have what is usual for their size, at 70 °C.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    kicad_part,
    parts::{Part, PartExt},
};

/// The field that says which variants of the board have the part. Without it, all have.
pub const CONFIG: &str = "Config";
/// Only on boards with a CAN bus.
pub const CAN: &str = "+can";
/// Only on boards that supply themselves from the solar side, for batteries that may switch off.
pub const HV_SUPPLY: &str = "+hv_supply";
/// Not a part to buy, such as a test point.
pub const INFO: &str = "+info";

kicad_part! {
    /// 1 %.
    pub struct Resistor0603 {
        symbol: "Device:R",
        footprint: "LibreSolar:R_0603_1608",
        footprint_pads: ["1", "2"],
        value: param,
        fields: { "Manufacturer" => "any", "Remarks" => "1%" },
        ratings: { power: 0.1 },
    }
}

kicad_part! {
    /// In series with a gate or with the supply of the gate driver.
    pub struct GateResistor {
        symbol: "Device:R",
        footprint: "LibreSolar:R_0805_2012",
        footprint_pads: ["1", "2"],
        value: "3R3",
        fields: { "Manufacturer" => "Yageo", "PartNumber" => "RC0805FR-073R3L" },
        ratings: { power: 0.125 },
    }
}

kicad_part! {
    pub struct SnubberResistor {
        symbol: "Device:R",
        footprint: "LibreSolar:R_1206_3216",
        footprint_pads: ["1", "2"],
        value: "4R7",
        fields: { "Manufacturer" => "Yageo", "PartNumber" => "RC1206FR-074R7L" },
        ratings: { power: 0.25 },
    }
}

kicad_part! {
    /// Between the two wires of the CAN bus. In the original it is not marked as a part for [`CAN`] only.
    pub struct TerminationResistor {
        symbol: "Device:R",
        footprint: "LibreSolar:R_1206_3216",
        footprint_pads: ["1", "2"],
        value: "120R",
        fields: { "Manufacturer" => "any", "Remarks" => "1%" },
    }
}

kicad_part! {
    /// 2 mΩ, 3 W.
    pub struct ShuntResistor {
        symbol: "Device:R",
        footprint: "LibreSolar:R_Bourns_CRE2512",
        footprint_pads: ["1", "2"],
        value: "2m",
        fields: { "Manufacturer" => "Bourns", "PartNumber" => "CRE2512-FZ-R002E-3" },
        ratings: { power: 3 },
    }
}

kicad_part! {
    /// 50 V and X7R, unless its field `Remarks` says something else.
    pub struct Capacitor0603 {
        symbol: "Device:C",
        footprint: "LibreSolar:C_0603_1608",
        footprint_pads: ["1", "2"],
        value: param,
        fields: { "Manufacturer" => "any" },
    }
}

kicad_part! {
    pub struct Capacitor0805 {
        symbol: "Device:C",
        footprint: "LibreSolar:C_0805_2012",
        footprint_pads: ["1", "2"],
        value: param,
        fields: { "Manufacturer" => "any", "Remarks" => "100V, X7S" },
    }
}

kicad_part! {
    pub struct Capacitor1210 {
        symbol: "Device:C",
        footprint: "LibreSolar:C_1210_3225",
        footprint_pads: ["1", "2"],
        value: "4.7µF",
        fields: { "Manufacturer" => "Murata", "PartNumber" => "GRJ32DC72A475KE11L", "Remarks" => "100V, X7S" },
    }
}

kicad_part! {
    pub struct FilmCapacitor {
        symbol: "Device:C",
        footprint: "Capacitor_THT:C_Rect_L7.2mm_W3.5mm_P5.00mm_FKS2_FKP2_MKS2_MKP2",
        value: "0.22µF",
        fields: {
            "Manufacturer" => "EPCOS / TDK",
            "PartNumber" => "B32529C224J",
            "Remarks" => "Alternative: Kemet MMK5224K63J01L16.5TA18",
        },
    }
}

kicad_part! {
    /// Aluminium electrolytic, for the solar side. Pin 1 is positive.
    pub struct SolarCapacitor {
        symbol: "Device:C_Polarized",
        footprint: "Capacitor_THT:CP_Radial_D18.0mm_P7.50mm",
        value: "560µF",
        fields: {
            "Manufacturer" => "United Chemi-Con",
            "PartNumber" => "EKZN101ELL561MM25S",
            "Remarks" => "100V, 2.75A, 18x25",
        },
        sim: {
            library: "models/parts.lib",
            name: "ELECTROLYTIC",
            pins: { "1" => "p", "2" => "n" },
            params: { "c" => "560u", "esr" => "27m" },
        },
        ratings: { voltage: 100, rms_current: 2.75 },
    }
}

kicad_part! {
    /// Aluminium electrolytic, for the battery side. Pin 1 is positive.
    pub struct BatteryCapacitor {
        symbol: "Device:C_Polarized",
        footprint: "Capacitor_THT:CP_Radial_D10.0mm_P5.00mm",
        value: "680µF",
        fields: { "Manufacturer" => "Panasonic", "PartNumber" => "EEU-FR1V681", "Remarks" => "35V, 2.18A, 10x20" },
        sim: {
            library: "models/parts.lib",
            name: "ELECTROLYTIC",
            pins: { "1" => "p", "2" => "n" },
            params: { "c" => "680u", "esr" => "20m" },
        },
        ratings: { voltage: 35, rms_current: 2.18 },
    }
}

kicad_part! {
    /// Two stacked cores MS-130060-2 (Sendust), 21 turns of 40 strands AWG 27.
    pub struct MainInductor {
        symbol: "Device:L",
        footprint: "LibreSolar:Inductor_Toroid_D32.8mm_4mm2",
        footprint_dir: "footprints",
        value: "53µH",
        fields: { "Manufacturer" => "Custom (see schematic)" },
        sim: {
            library: "models/parts.lib",
            name: "MAIN_INDUCTOR",
            pins: { "1" => "a", "2" => "b" },
        },
    }
}

kicad_part! {
    pub struct FilterInductor {
        symbol: "Device:L",
        footprint: "Inductor_SMD:L_0805_2012Metric",
        value: "4.7µH",
        fields: { "Manufacturer" => "Murata", "PartNumber" => "LQM21PN4R7NGRD" },
    }
}

kicad_part! {
    pub struct BuckInductor {
        symbol: "Device:L",
        footprint: "LibreSolar:Bourns_SRN6045TA",
        footprint_pads: ["1", "2"],
        value: "47µH",
        fields: {
            "Manufacturer" => "Tayo Yuden",
            "PartNumber" => "NR6045T470M",
            "Remarks" => "Alternative: Bourns SRR6045TA-470Y",
        },
    }
}

kicad_part! {
    /// Schottky diode, 40 V and 1 A.
    pub struct Ss14fl {
        symbol: "Device:D_Schottky",
        footprint: "Diode_SMD:D_SOD-123",
        value: "SS14FL",
        pins: { "1" => "k", "2" => "a" },
        fields: {
            "Manufacturer" => "ON Semiconductor",
            "PartNumber" => "SS14FL",
            "Remarks" => "Alternative: Nexperia PMEG4010EGWX",
        },
        sim: {
            library: "models/parts.lib",
            name: "SS14FL_D",
            pins: { "1" => "K", "2" => "A" },
        },
        ratings: { voltage: 40 },
    }
}

kicad_part! {
    /// Schottky diode, 60 V and 1 A.
    pub struct Ss16fp {
        symbol: "Device:D_Schottky",
        footprint: "Diode_SMD:D_PowerDI-123",
        value: "SS16FP",
        pins: { "1" => "k", "2" => "a" },
        fields: { "Manufacturer" => "Diodes Inc.", "PartNumber" => "SS16FP", "Remarks" => "Alternative: DFLS160-7" },
        sim: {
            library: "models/parts.lib",
            name: "SS16FP_D",
            pins: { "1" => "K", "2" => "A" },
        },
    }
}

kicad_part! {
    /// Schottky diode, 60 V and 2 A.
    pub struct Nrvts260 {
        symbol: "Device:D_Schottky",
        footprint: "Diode_SMD:D_SOD-123",
        value: "NRVTS260ESFT1G",
        pins: { "1" => "k", "2" => "a" },
        fields: {
            "Manufacturer" => "On Semiconductor",
            "PartNumber" => "NRVTS260ESFT1G",
            "Remarks" => "Alternative: Nexperia PMEG6020ER,115",
            "Config" => "+can",
        },
    }
}

kicad_part! {
    pub struct D1n4148 {
        symbol: "Device:D",
        footprint: "LibreSolar:D_SOD-123",
        footprint_pads: ["1", "2"],
        value: "1N4148",
        pins: { "1" => "k", "2" => "a" },
        fields: { "Manufacturer" => "Diodes Inc.", "PartNumber" => "1N4148W-7-F" },
        sim: {
            library: "models/parts.lib",
            name: "D1N4148W",
            pins: { "1" => "K", "2" => "A" },
        },
        ratings: { power: 0.4, voltage: 100, rms_current: 0.3 },
    }
}

kicad_part! {
    /// Two Schottky diodes in series, from `a` over `middle` to `k`.
    pub struct Bas70x04 {
        symbol: "Diode:BAS40-04",
        footprint: "Package_TO_SOT_SMD:SOT-23",
        value: "BAS70-04",
        pins: { "1" => "a", "2" => "k", "3" => "middle" },
        fields: { "Manufacturer" => "ON Semiconductor", "PartNumber" => "BAS70-04LT1G" },
        sim: {
            library: "models/parts.lib",
            name: "BAS70_04",
            pins: { "1" => "a", "2" => "k", "3" => "mid" },
        },
        ratings: { voltage: 70 },
    }
}

kicad_part! {
    /// Zener diode, 12 V.
    pub struct Zener12V {
        symbol: "Device:D_Zener",
        footprint: "Diode_SMD:D_SOT-23_ANK",
        footprint_pads: ["1", "2"],
        value: "12V",
        pins: { "1" => "k", "2" => "a" },
        fields: {
            "Manufacturer" => "ON Semiconductor",
            "PartNumber" => "SZBZX84C12LT3G",
            "Remarks" => "Alternative: Diodes Inc. BZX84C12-7-F",
        },
        sim: {
            library: "models/parts.lib",
            name: "BZX84C12",
            pins: { "1" => "K", "2" => "A" },
        },
        ratings: { power: 0.25 },
    }
}

kicad_part! {
    /// Zener diode, 47 V.
    pub struct Zener47V {
        symbol: "Device:D_Zener",
        footprint: "Diode_SMD:D_SOT-23_ANK",
        footprint_pads: ["1", "2"],
        value: "47V",
        pins: { "1" => "k", "2" => "a" },
        fields: {
            "Manufacturer" => "ON Semiconductor",
            "PartNumber" => "SZBZX84C47LT1G",
            "Remarks" => "Alternative: Diodes Inc. BZX84C47-7-F",
            "Config" => "+hv_supply",
        },
        sim: {
            library: "models/parts.lib",
            name: "BZX84C47",
            pins: { "1" => "K", "2" => "A" },
        },
        ratings: { power: 0.25 },
    }
}

kicad_part! {
    /// The order number ends with a space in the original too.
    pub struct Varistor {
        symbol: "Device:Varistor",
        footprint: "Varistor:RV_Disc_D12mm_W4.3mm_P7.5mm",
        value: "82V",
        fields: { "Manufacturer" => "Bourns", "PartNumber" => "MOV-10D820K " },
        spice: excluded,
    }
}

kicad_part! {
    /// 100 V and 4.5 mΩ, isolated TO-220, for the large heatsink.
    pub struct PowerMosfet {
        symbol: "Transistor_FET:Q_NMOS_GDS",
        footprint: "LibreSolar:TO-220-3_Horizontal_BottomHeatsink",
        footprint_pads: ["1", "2", "3"],
        value: "IPA045N10N3G",
        pins: { "1" => "g", "2" => "d", "3" => "s" },
        fields: {
            "Manufacturer" => "Infineon",
            "PartNumber" => "IPA045N10N3G",
            "Remarks" => "Alternative: IPP045N10N3G",
        },
        sim: {
            library: "models/parts.lib",
            name: "IPA045N10N3_NMOS",
            pins: { "1" => "g", "2" => "d", "3" => "s" },
        },
        ratings: { power: 39, voltage: 100, rms_current: 64 },
    }
}

kicad_part! {
    /// 100 V, with a logic level gate.
    pub struct Buk98180 {
        symbol: "Transistor_FET:Q_NMOS_GDS",
        footprint: "Package_TO_SOT_SMD:SOT-223-3_TabPin2",
        value: "BUK98180-100A",
        pins: { "1" => "g", "2" => "d", "3" => "s" },
        fields: {
            "Manufacturer" => "Nexperia",
            "PartNumber" => "BUK98180-100A/CUX",
            "Remarks" => "Alternative: Fairchild FQT7N10LTF",
            "Config" => "+hv_supply",
        },
        sim: {
            library: "models/parts.lib",
            name: "BUK98180_NMOS",
            pins: { "1" => "G", "2" => "D", "3" => "S" },
        },
        ratings: { voltage: 100 },
    }
}

kicad_part! {
    /// NPN.
    pub struct Bc846b {
        symbol: "Transistor_BJT:BC846",
        footprint: "LibreSolar:SOT-23",
        footprint_pads: ["1", "2", "3"],
        value: "BC846B",
        ref_prefix: "T",
        pins: { "1" => "b", "2" => "e", "3" => "c" },
        fields: { "Manufacturer" => "ON Semiconductor", "PartNumber" => "BC846BLT1G" },
        sim: {
            library: "models/parts.lib",
            name: "QBC846B",
            pins: { "1" => "B", "2" => "E", "3" => "C" },
        },
        ratings: { power: 0.225, voltage: 65, rms_current: 0.1 },
    }
}

kicad_part! {
    /// PNP.
    pub struct Bc856b {
        symbol: "Transistor_BJT:BC856",
        footprint: "LibreSolar:SOT-23",
        footprint_pads: ["1", "2", "3"],
        value: "BC856B",
        ref_prefix: "T",
        pins: { "1" => "b", "2" => "e", "3" => "c" },
        fields: { "Manufacturer" => "ON Semiconductor", "PartNumber" => "BC856BLT1G" },
        sim: {
            library: "models/parts.lib",
            name: "QBC856B",
            pins: { "1" => "B", "2" => "E", "3" => "C" },
        },
        ratings: { power: 0.225, voltage: 65, rms_current: 0.1 },
    }
}

kicad_part! {
    /// TI: gate driver for a half bridge.
    pub struct Lm5107 {
        symbol: "MPPT_2420_HC:LM5107",
        footprint: "LibreSolar:SOIC-8_3.9x4.9mm_Pitch1.27mm",
        symbol_dir: "symbols",
        footprint_pads: ["1", "2", "3", "4", "5", "6", "7", "8"],
        pins: {
            "1" => "vdd", "2" => "hi", "3" => "li", "4" => "vss", "5" => "lo", "6" => "hs", "7" => "ho",
            "8" => "hb",
        },
        fields: { "Manufacturer" => "Texas Instruments", "PartNumber" => "LM5107MAX/NOPB" },
        sim: {
            library: "models/parts.lib",
            name: "LM5107_DRIVER",
            pins: { "1" => "vdd", "2" => "hi", "3" => "li", "4" => "vss", "5" => "lo", "6" => "hs", "7" => "ho", "8" => "hb" },
        },
    }
}

kicad_part! {
    /// TI: amplifier for the voltage of a shunt. The version A1 has a gain of 25.
    pub struct Ina186 {
        symbol: "MPPT_2420_HC:INA186",
        footprint: "Package_TO_SOT_SMD:SOT-363_SC-70-6",
        symbol_dir: "symbols",
        pins: {
            "1" => "reference", "2" => "gnd", "3" => "vs", "4" => "in_p", "5" => "in_n", "6" => "out",
        },
        fields: { "Manufacturer" => "Texas Instruments", "PartNumber" => "INA186A1IDCKR" },
        sim: {
            library: "models/parts.lib",
            name: "INA186A1_AMP",
            pins: { "1" => "reference", "2" => "gnd_", "3" => "vs", "4" => "in_p", "5" => "in_n", "6" => "out" },
        },
    }
}

kicad_part! {
    /// TI: step-down converter, 60 V and 0.6 A. KiCad has the symbol of the automotive version, with the same pins.
    pub struct Lmr16006x {
        symbol: "Regulator_Switching:LMR16006YQ",
        footprint: "LibreSolar:SOT-23-6",
        footprint_pads: ["1", "2", "3", "4", "5", "6"],
        value: "LMR16006X",
        pins: {
            "1" => "cb", "2" => "gnd", "3" => "fb", "4" => "en", "5" => "vin", "6" => "sw",
        },
        fields: { "Manufacturer" => "Texas Instruments", "PartNumber" => "LMR16006XDDCR" },
        sim: {
            library: "models/parts.lib",
            name: "LMR16006X_AVERAGED",
            pins: { "1" => "cb", "2" => "gnd_", "3" => "fb", "5" => "vin", "6" => "sw" },
            ignored: ["4"],
        },
    }
}

kicad_part! {
    /// TI: CAN transceiver for 3.3 V.
    pub struct Tcan334 {
        symbol: "Interface_CAN_LIN:TCAN334",
        footprint: "LibreSolar:SOIC-8_3.9x4.9mm_Pitch1.27mm",
        footprint_pads: ["1", "2", "3", "4", "5", "6", "7", "8"],
        pins: {
            "1" => "txd", "2" => "gnd", "3" => "vcc", "4" => "rxd", "5" => "shdn", "6" => "canl", "7" => "canh",
            "8" => "stb",
        },
        fields: { "Manufacturer" => "Texas Instruments", "PartNumber" => "TCAN334DR", "Config" => "+can" },
    }
}

kicad_part! {
    /// Flash memory, 8 Mbit. The original has the symbol of the W25Q128 too, with the same pins.
    pub struct W25q80 {
        symbol: "Memory_Flash:W25Q128JVS",
        footprint: "LibreSolar:SOIC-8_3.9x4.9mm_Pitch1.27mm",
        footprint_pads: ["1", "2", "3", "4", "5", "6", "7", "8"],
        value: "W25Q80DVS",
        pins: {
            "1" => "cs", "2" => "do_io1", "3" => "io2", "4" => "gnd", "5" => "di_io0", "6" => "clk",
            "7" => "io3", "8" => "vcc",
        },
        fields: { "Manufacturer" => "Winbond", "PartNumber" => "W25Q80DVSNIG" },
    }
}

kicad_part! {
    pub struct Stm32g431cb {
        symbol: "MCU_ST_STM32G4:STM32G431CBTx",
        footprint: "Package_QFP:LQFP-48_7x7mm_P0.5mm",
        pins: {
            "1" => "vbat", "2" => "pc13", "3" => "pc14", "4" => "pc15", "5" => "pf0", "6" => "pf1",
            "7" => "nrst", "8" => "pa0", "9" => "pa1", "10" => "pa2", "11" => "pa3", "12" => "pa4",
            "13" => "pa5", "14" => "pa6", "15" => "pa7", "16" => "pb0", "17" => "pb1", "18" => "pb2",
            "19" => "vssa", "20" => "vref", "21" => "vdda", "22" => "pb10", "23" => "vss1", "24" => "vdd1",
            "25" => "pb11", "26" => "pb12", "27" => "pb13", "28" => "pb14", "29" => "pb15", "30" => "pa8",
            "31" => "pa9", "32" => "pa10", "33" => "pa11", "34" => "pa12", "35" => "vss2", "36" => "vdd2",
            "37" => "pa13", "38" => "pa14", "39" => "pa15", "40" => "pb3", "41" => "pb4", "42" => "pb5",
            "43" => "pb6", "44" => "pb7", "45" => "pb8", "46" => "pb9", "47" => "vss3", "48" => "vdd3",
        },
        fields: { "Manufacturer" => "ST Microelectronics", "PartNumber" => "STM32G431CBT6" },
    }
}

kicad_part! {
    /// Ceramic, with its capacitors. Good enough for CAN.
    pub struct Resonator {
        symbol: "Device:Resonator",
        footprint: "LibreSolar:Resonator_Murata_CSTNE",
        footprint_pads: ["1", "2", "3"],
        value: "8MHz",
        pins: { "1" => "x1", "2" => "gnd", "3" => "x2" },
        fields: {
            "Manufacturer" => "Murata",
            "PartNumber" => "CSTNE8M00GH5C000R0",
            "Remarks" => "0.07%",
            "Config" => "+can",
        },
    }
}

kicad_part! {
    /// NTC.
    pub struct Thermistor {
        symbol: "Device:Thermistor_NTC",
        footprint: "Capacitor_THT:C_Disc_D3.8mm_W2.6mm_P2.50mm",
        value: "10k",
        ref_prefix: "RT",
        fields: { "Manufacturer" => "TDK", "PartNumber" => "NTCG163JF103FT1S" },
    }
}

kicad_part! {
    /// Two LEDs, red and green. Antiparallel here: the direction of the current selects one.
    pub struct DualLed {
        symbol: "Device:LED_Dual_AKAK",
        footprint: "LED_SMD:LED_Avago_PLCC4_3.2x2.8mm_CW",
        value: "LED_Dual_PLCC4",
        ref_prefix: "LED",
        pins: { "1" => "a1", "2" => "k1", "3" => "a2", "4" => "k2" },
        fields: { "Manufacturer" => "Lite-On", "PartNumber" => "LTST-E682KRKGWT" },
    }
}

kicad_part! {
    /// Screw terminal, 9.5 mm. Pin 1 is positive.
    pub struct PowerTerminal {
        symbol: "Connector:Screw_Terminal_01x02",
        footprint: "LibreSolar:Phoenix_Contact_MKDS_5-2-9,5",
        footprint_pads: ["1", "2"],
        value: "MKDS 5/ 2-9,5",
        pins: { "1" => "pos", "2" => "neg" },
        fields: {
            "Manufacturer" => "Phoenix Contact",
            "PartNumber" => "1714971",
            "Remarks" => "Alternative: DECA MB910-952M",
        },
    }
}

kicad_part! {
    /// For a car fuse.
    pub struct FuseHolder {
        symbol: "Device:Fuse",
        footprint: "LibreSolar:Keystone-Fuse-3557-2",
        footprint_dir: "footprints",
        value: "Fuse_Holder",
        ref_prefix: "XF",
        fields: { "Manufacturer" => "Keystone", "PartNumber" => "3557-2" },
        sim: {
            library: "models/parts.lib",
            name: "FUSE",
            pins: { "1" => "a", "2" => "b" },
        },
    }
}

kicad_part! {
    /// The car fuse in the holder. It has no pins and no pads.
    pub struct PlugInFuse {
        symbol: "MPPT_2420_HC:Fuse_PlugIn",
        footprint: "LibreSolar:NULL",
        symbol_dir: "symbols",
        footprint_dir: "footprints",
        value: "25A",
        fields: { "Manufacturer" => "Littelfuse", "PartNumber" => "0287025.PXCN" },
    }
}

kicad_part! {
    pub struct Rj45 {
        symbol: "Connector:8P8C",
        footprint: "LibreSolar:RJ45_8P8C",
        footprint_pads: ["1", "2", "3", "4", "5", "6", "7", "8"],
        value: "8P8C",
        fields: { "Manufacturer" => "Amphenol FCI", "PartNumber" => "54602-908LF", "Config" => "+can" },
    }
}

kicad_part! {
    /// Resets itself.
    pub struct Polyfuse {
        symbol: "Device:Polyfuse_Small",
        footprint: "Fuse:Fuse_1206_3216Metric",
        value: "500mA",
        fields: { "Manufacturer" => "Bel Fuse", "PartNumber" => "0ZCJ0050AF2E", "Config" => "+can" },
    }
}

kicad_part! {
    /// A pin header, closed with a jumper by default.
    pub struct TerminationJumper {
        symbol: "Jumper:Jumper_2_Small_Bridged",
        footprint: "Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical",
        value: "Jumper_NC_Small",
        fields: { "Config" => "+can" },
    }
}

kicad_part! {
    /// JST PH, for a device that the firmware monitors.
    pub struct PeripheralConnector {
        symbol: "Connector_Generic:Conn_01x03",
        footprint: "Connector_JST:JST_PH_B3B-PH-K_1x03_P2.00mm_Vertical",
        value: "JST PH",
        pins: { "1" => "info", "2" => "gnd", "3" => "supply" },
        fields: { "Manufacturer" => "JST", "PartNumber" => "PH B3B-PH-K 1x3, pitch 2.0mm", "Remarks" => "LS.pwr" },
    }
}

kicad_part! {
    /// The Universal Extension Connector of Olimex: 3.3 V, UART, I²C and SPI.
    pub struct UextConnector {
        symbol: "Connector_Generic:Conn_02x05_Odd_Even",
        footprint: "LibreSolar:Box_Header_2x05x2.54mm_Straight",
        footprint_pads: ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        value: "UEXT",
        pins: {
            "1" => "v3v3", "2" => "gnd", "3" => "txd", "4" => "rxd", "5" => "scl", "6" => "sda", "7" => "miso",
            "8" => "mosi", "9" => "sck", "10" => "ssel",
        },
        fields: { "Manufacturer" => "any", "PartNumber" => "Box header 2x5, 2.54mm pitch" },
    }
}

kicad_part! {
    /// The original has the order text of a header with five pins, as the next one.
    pub struct UartHeader {
        symbol: "Connector_Generic:Conn_01x02",
        footprint: "Connector_PinHeader_2.54mm:PinHeader_1x02_P2.54mm_Vertical",
        value: "CONN_01X02",
        ref_prefix: "P",
        pins: { "1" => "tx", "2" => "rx" },
        fields: { "Manufacturer" => "any", "PartNumber" => "Pin header 1x5, 2.54mm pitch" },
    }
}

kicad_part! {
    /// For the debugger on a Nucleo board of ST.
    pub struct SwdHeader {
        symbol: "Connector_Generic:Conn_01x05",
        footprint: "Connector_PinHeader_2.54mm:PinHeader_1x05_P2.54mm_Vertical",
        value: "ST_Nucleo_SWD",
        ref_prefix: "SWD",
        pins: { "1" => "vcc", "2" => "swclk", "3" => "gnd", "4" => "swdio", "5" => "nrst" },
        fields: { "Manufacturer" => "any", "PartNumber" => "Pin header 1x5, 2.54mm pitch" },
    }
}

kicad_part! {
    pub struct TestPoint {
        symbol: "Connector:TestPoint",
        footprint: "TestPoint:TestPoint_Pad_D1.5mm",
        value: "1.5mm",
        spice: excluded,
        fields: { "Config" => "+info" },
    }
}

kicad_part! {
    /// For an M3 screw.
    pub struct MountingHole {
        symbol: "Mechanical:MountingHole",
        footprint: "MountingHole:MountingHole_3.2mm_M3",
        value: "Mounting_Hole",
        ref_prefix: "MK",
        fields: { "Config" => "+info" },
    }
}

kicad_part! {
    /// The file calls its only pad `~`, which was no number in older versions of KiCad.
    pub struct Fiducial {
        symbol: "Mechanical:Fiducial",
        footprint: "LibreSolar:Fiducial_0.7mm",
        footprint_pads: [],
        value: "Fiducial",
        fields: { "Config" => "+info" },
    }
}

kicad_part! {
    pub struct LibreSolarLogo {
        symbol: "MPPT_2420_HC:Logo",
        footprint: "LibreSolar:LIBRESOLAR_LOGO",
        symbol_dir: "symbols",
        footprint_pads: [],
        value: "LIBRE_SOLAR",
        fields: { "Config" => "+info" },
    }
}

kicad_part! {
    pub struct OpenHardwareLogo {
        symbol: "MPPT_2420_HC:Logo",
        footprint: "Symbol:OSHW-Logo_5.7x6mm_SilkScreen",
        symbol_dir: "symbols",
        value: "OPEN_HARDWARE",
        fields: { "Config" => "+info" },
    }
}

/// The part with another order number and other remarks than its type.
pub fn ordered<P: Part>(
    part: P,
    manufacturer: &str,
    number: &str,
    remarks: &str,
) -> impl Part<Pins = P::Pins> + use<P> {
    part.with_field("Manufacturer", manufacturer)
        .with_field("PartNumber", number)
        .with_field("Remarks", remarks)
}

/// A capacitor for the solar side.
pub fn for_100v(value: &str) -> impl Part + use<> {
    Capacitor0603::new(value).with_field("Remarks", "100V, X7R")
}

/// 2.2 µF, for a low voltage.
pub fn c_2u2() -> impl Part + use<> {
    Capacitor0603::new("2.2µF").with_field("Remarks", "25V, X5R")
}

/// Adds a part with pins 1 and 2, from `p1` to `p2`.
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
    let point = c.instantiate_part(Named(name, TestPoint::new()));
    c.connect(point.p1, node);
}
