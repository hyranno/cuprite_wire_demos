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
    /// Nordic nRF52833, QFN40: the debugger.
    ///
    /// Its symbol leaves the types of the pins unspecified, so they are given here, from the pin table of the
    /// product specification. They are for a supply at VDDH, as on this board: a regulator inside then makes VDD,
    /// so one of the 4 VDD pins, which are one net, is its output. The pins `ant` and `dec5` are not used and
    /// keep the type of the symbol.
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
        pin_types: {
            // Supplies.
            "9" => power_in, "10" => power_in, "8" => power_out, "18" => power_in, "30" => power_in,
            "40" => power_in, "25" => power_in, "37" => power_in, "41" => power_in,
            // Regulators inside: the output of the DC/DC converter, and the pins for the capacitors.
            "39" => power_out, "1" => passive, "11" => passive, "26" => passive, "27" => passive,
            "38" => passive,
            // The crystal.
            "28" => passive, "29" => passive,
            // USB and SWD.
            "12" => bidirectional, "13" => bidirectional, "19" => bidirectional, "20" => input,
            // GPIO; pin 16 is also the reset.
            "2" => bidirectional, "3" => bidirectional, "4" => bidirectional, "5" => bidirectional,
            "6" => bidirectional, "7" => bidirectional, "14" => bidirectional, "15" => bidirectional,
            "16" => bidirectional, "17" => bidirectional, "22" => bidirectional, "23" => bidirectional,
            "31" => bidirectional, "32" => bidirectional, "33" => bidirectional, "34" => bidirectional,
            "35" => bidirectional, "36" => bidirectional,
        },
        fields: { "LCSC" => "C2895249" },
    }
}

kicad_part! {
    /// Fanstel BM15x: a module with the nRF54L15, its 32 MHz crystal and the antenna.
    ///
    /// The pins have the names of the ports, in lower case. The symbol has 9 more pads for GND and VDD,
    /// `gnd2` to `gnd9` and `vdd2`.
    pub struct Bm15x {
        symbol: "nordic-lib-kicad-nrf54-modules:BM15x",
        footprint: "nordic-lib-kicad-nrf54-modules:BM15x-LGA-45_15.8x10mm",
        symbol_dir: "libs/nordic-lib-kicad/symbols",
        footprint_dir: "libs/nordic-lib-kicad/footprints",
        pins: {
            "J4" => "p0_00", "K4" => "p0_01", "K2" => "p0_02", "J2" => "p0_03", "H2" => "p0_04",
            "D8" => "p1_00_xl1", "C9" => "p1_01_xl2", "D9" => "p1_02_nfc1", "E8" => "p1_03_nfc2",
            "E9" => "p1_04", "F8" => "p1_05", "F9" => "p1_06", "G9" => "p1_07", "G8" => "p1_08",
            "A3" => "p1_09", "B2" => "p1_10", "B3" => "p1_11", "B4" => "p1_12", "B5" => "p1_13",
            "B6" => "p1_14",
            "H9" => "p2_00", "J9" => "p2_01", "J8" => "p2_02", "J7" => "p2_03", "K9" => "p2_04",
            "K8" => "p2_05", "K7" => "p2_06", "J6" => "p2_07", "K6" => "p2_08", "J5" => "p2_09",
            "K5" => "p2_10",
            "J3" => "swdio", "K3" => "swdclk", "G2" => "reset",
            "B8" => "vdd1", "C8" => "vdd2",
            "A1" => "gnd1", "A9" => "gnd2", "B1" => "gnd3", "B7" => "gnd4", "B9" => "gnd5",
            "D1" => "gnd6", "E1" => "gnd7", "F1" => "gnd8", "H8" => "gnd9",
        },
        fields: { "LCSC" => "C9900148376" },
    }
}

kicad_part! {
    /// 16 Mbit QSPI flash. The symbol is that of the 32 Mbit part with the same pins, as in the original.
    pub struct W25q16 {
        symbol: "Memory_Flash:W25Q32JVZP",
        footprint: "Package_SON:Winbond_USON-8-1EP_3x2mm_P0.5mm_EP0.2x1.6mm",
        value: "W25Q16JVUXIQ",
        pins: {
            "1" => "cs", "2" => "io1", "3" => "io2", "4" => "gnd", "5" => "io0", "6" => "clk",
            "7" => "io3", "8" => "vcc", "9" => "ep",
        },
        fields: { "LCSC" => "C2843335" },
    }
}

kicad_part! {
    pub struct Crystal32kHz {
        symbol: "Device:Crystal_Small",
        footprint: "Crystal:Crystal_SMD_3215-2Pin_3.2x1.5mm",
        value: "32.768KHz",
        fields: { "LCSC" => "C32346" },
    }
}

kicad_part! {
    pub struct Led0603 {
        symbol: "Device:LED_Small",
        footprint: "LED_SMD:LED_0603_1608Metric",
        pins: { "1" => "cathode", "2" => "anode" },
        fields: { "LCSC" => "C125103" },
    }
}

kicad_part! {
    pub struct PushButton {
        symbol: "Switch:SW_Push",
        footprint: "Button_Switch_SMD:SW_Push_1P1T_NO_Vertical_Wuerth_434133025816",
        fields: { "LCSC" => "C139797" },
    }
}

kicad_part! {
    /// The connector of the NFC antenna, HCTL HC-FPC-05-09-5RLTAG: 5 contacts at 0.5 mm.
    ///
    /// Its footprint is in the original project only and is not copied here (see `NOTICE`), so the pads are
    /// listed. `cargo cuprite check-footprints` compares them with the downloaded footprint.
    pub struct NfcConnector {
        symbol: "Connector_Generic_MountingPin:Conn_01x05_MountingPin",
        footprint: "RoyalBlue54L-Feather-Connector_FFC-FPC:CONN-SMD_5P-P0.50_HCTL_HC-FPC-05-09-5RLTAG",
        footprint_pads: ["1", "2", "3", "4", "5", "MP"],
        pins: { "MP" => "mount" },
    }
}

kicad_part! {
    /// A pin header with the footprint of the original: KiCad's, with a second pad for each contact,
    /// 1.27 mm to the side. It is not copied here either, see [`NfcConnector`].
    pub struct PinHeader12 {
        symbol: "Connector:Conn_01x12_Pin",
        footprint: "RoyalBlue54L-Feather-Connector_PinHeader_2.54mm:PinHeader_1x12_P2.54mm_Vertical",
        footprint_pads: ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12"],
    }
}

kicad_part! {
    /// The longer one of the two headers, see [`PinHeader12`].
    pub struct PinHeader16 {
        symbol: "Connector:Conn_01x16_Pin",
        footprint: "RoyalBlue54L-Feather-Connector_PinHeader_2.54mm:PinHeader_1x16_P2.54mm_Vertical",
        footprint_pads: [
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16",
        ],
    }
}

kicad_part! {
    /// JST PH, 2 contacts.
    pub struct BatteryConnector {
        symbol: "Connector_Generic_MountingPin:Conn_01x02_MountingPin",
        footprint: "Connector_JST:JST_PH_S2B-PH-SM4-TB_1x02-1MP_P2.00mm_Horizontal",
        pins: { "MP" => "mount" },
        fields: { "LCSC" => "C295747" },
    }
}

kicad_part! {
    /// JST SH, 4 contacts.
    pub struct QwiicConnector {
        symbol: "Connector_Generic_MountingPin:Conn_01x04_MountingPin",
        footprint: "Connector_JST:JST_SH_SM04B-SRSS-TB_1x04-1MP_P1.00mm_Horizontal",
        pins: { "MP" => "mount" },
        fields: { "LCSC" => "C3029343" },
    }
}

kicad_part! {
    /// A hole of 2.5 mm without copper. Nothing is mounted: use it with `dnp()`.
    pub struct MountingHole {
        symbol: "Mechanical:MountingHole",
        footprint: "MountingHole:MountingHole_2.5mm",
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

kicad_part! {
    /// A larger bare pad, to be reached with a probe or a pogo pin. Use it with `dnp()`.
    pub struct TestPoint2mm {
        symbol: "Connector:TestPoint_Small",
        footprint: "TestPoint:TestPoint_Pad_D2.0mm",
        value: "TestPoint",
    }
}

/// Adds a test point to the net of `node`.
#[track_caller]
pub fn test_point(c: &mut CircuitBuilder, name: &str, node: Node) {
    let point = c.instantiate_part(Named(name, TestPoint::new().dnp()));
    c.connect(point.p1, node);
}

/// The part with its LCSC order number, as in the original schematic.
pub fn lcsc<P: Part>(part: P, number: &str) -> impl Part<Pins = P::Pins> {
    part.with_field("LCSC", number)
}

/// Adds a capacitor from `rail` to `gnd`.
#[track_caller]
pub fn bypass(
    c: &mut CircuitBuilder,
    name: &str,
    capacitor: impl Part + 'static,
    rail: Node,
    gnd: Node,
) {
    let capacitor = c.instantiate_part(Named(name, capacitor));
    c.connect(capacitor["1"], rail);
    c.connect(capacitor["2"], gnd);
}

pub fn c_100n() -> impl Part<Pins = Capacitor0402Nodes> + 'static {
    lcsc(Capacitor0402::new("100n"), "C307331")
}

pub fn c_1u() -> impl Part<Pins = Capacitor0402Nodes> + 'static {
    lcsc(Capacitor0402::new("1u"), "C52923")
}

pub fn c_4u7() -> impl Part<Pins = Capacitor0402Nodes> + 'static {
    lcsc(Capacitor0402::new("4.7u"), "C23733")
}

pub fn r_100k() -> impl Part<Pins = Resistor0402Nodes> + 'static {
    lcsc(Resistor0402::new("100k"), "C25741")
}

pub fn r_10k() -> impl Part<Pins = Resistor0402Nodes> + 'static {
    lcsc(Resistor0402::new("10k"), "C25744")
}
