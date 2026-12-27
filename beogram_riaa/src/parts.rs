//! Part types, generated from the KiCad libraries at compile time.
//!
//! Almost everything is 1206, to be soldered by hand if needed. The order numbers are given with each
//! part ([`ordered`]), as parts of the same value come from different makers.

use cuprite_wire::{
    circuit::{CircuitBuilder, IntoPart, Named, Node},
    kicad_part,
    parts::{Part, PartExt},
};

kicad_part! {
    pub struct Resistor1206 {
        symbol: "Device:R",
        footprint: "Resistor_SMD:R_1206_3216Metric_Pad1.30x1.75mm_HandSolder",
        value: param,
    }
}

kicad_part! {
    /// Ceramic. At the 10 V to 20 V across most of them here, the 10 µF and 22 µF ones keep about half of
    /// their capacitance.
    pub struct Capacitor1206 {
        symbol: "Device:C_Small",
        footprint: "Capacitor_SMD:C_1206_3216Metric_Pad1.33x1.80mm_HandSolder",
        value: param,
    }
}

kicad_part! {
    /// Film, through-hole, soldered by hand after the assembly.
    pub struct FilmCapacitor {
        symbol: "Device:C",
        footprint: "Capacitor_THT:C_Rect_L7.2mm_W4.5mm_P5.00mm_FKS2_FKP2_MKS2_MKP2",
        value: param,
    }
}

kicad_part! {
    /// Aluminium electrolytic, 5 mm. Pin 1 is positive.
    pub struct Electrolytic5mm {
        symbol: "Device:C_Polarized_Small",
        footprint: "Capacitor_SMD:CP_Elec_5x5.4",
        value: param,
    }
}

kicad_part! {
    /// Aluminium electrolytic, 6.3 mm. Pin 1 is positive.
    pub struct Electrolytic6mm {
        symbol: "Device:C_Polarized_Small",
        footprint: "Capacitor_SMD:CP_Elec_6.3x7.7",
        value: param,
    }
}

kicad_part! {
    pub struct DiodeSma {
        symbol: "Device:D",
        footprint: "Diode_SMD:D_SMA",
        value: param,
        pins: { "1" => "k", "2" => "a" },
        spice: none,
    }
}

kicad_part! {
    /// Dual op-amp. Each channel has one: unit 1 is its first stage, unit 2 the second.
    ///
    /// The footprint is not in this repository (see `NOTICE`), so its pads are listed.
    pub struct Opa2134 {
        symbol: "Amplifier_Operational:OPA2134",
        footprint: "OPA2134:D8",
        footprint_pads: ["1", "2", "3", "4", "5", "6", "7", "8"],
        pins: { "4" => "v_neg", "8" => "v_pos" },
        unit_pins: { "1" => "out", "2" => "in_n", "3" => "in_p" },
    }
}

kicad_part! {
    /// Adjustable regulator, 1.25 V between `out` and `adj`.
    pub struct Lm317 {
        symbol: "Regulator_Linear:LM317_TO-220",
        footprint: "Package_TO_SOT_SMD:TO-263-2",
        value: "LM317",
        pins: { "1" => "adj", "2" => "out", "3" => "input" },
    }
}

kicad_part! {
    /// Darlington transistor, NPN.
    pub struct Bcv49 {
        symbol: "Transistor_BJT:Q_NPN_BCE",
        footprint: "Package_TO_SOT_SMD:SOT-89-3_Handsoldering",
        value: "BCV49",
        pins: { "1" => "b", "2" => "c", "3" => "e" },
        spice: none,
    }
}

kicad_part! {
    /// Relay with two changeover contacts, shown without current in the coil: `com` rests on `nc`.
    ///
    /// KiCad's library has renumbered the pads since the original was drawn (see `differences.md`).
    pub struct MuteRelay {
        symbol: "Relay:Omron_G6K-2",
        footprint: "Relay_SMD:Relay_DPDT_Omron_G6K-2F-Y",
        value: "G6K-2F-Y DC24",
        pins: {
            "A1" => "coil_pos", "A2" => "coil_neg",
            "12" => "nc1", "11" => "com1", "14" => "no1",
            "22" => "nc2", "21" => "com2", "24" => "no2",
        },
    }
}

kicad_part! {
    pub struct Trimmer {
        symbol: "Device:R_Potentiometer",
        footprint: "Potentiometer_SMD:Potentiometer_Bourns_3314G_Vertical",
        value: param,
        pins: { "2" => "wiper" },
        spice: none,
    }
}

kicad_part! {
    /// Joins two nets at one place on the board.
    pub struct NetTie {
        symbol: "Device:NetTie_2",
        footprint: "NetTie:NetTie-2_SMD_Pad0.5mm",
        value: "NetTie_2",
    }
}

kicad_part! {
    /// Two rows of 9 contacts, numbered across the rows.
    pub struct Socket2x09 {
        symbol: "Connector_Generic:Conn_02x09_Odd_Even",
        footprint: "Connector_PinSocket_2.54mm:PinSocket_2x09_P2.54mm_Horizontal",
        value: param,
        ref_prefix: "P",
    }
}

kicad_part! {
    pub struct Socket1x06 {
        symbol: "Connector_Generic:Conn_01x06",
        footprint: "Connector_PinSocket_2.54mm:PinSocket_1x06_P2.54mm_Vertical",
        value: param,
        ref_prefix: "P",
    }
}

/// The part with its maker, the number of the maker and that of LCSC.
pub fn ordered<P: Part>(
    part: P,
    manufacturer: &str,
    mpn: &str,
    lcsc: &str,
) -> impl Part<Pins = P::Pins> {
    part.with_field("Manufacturer", manufacturer)
        .with_field("MPN", mpn)
        .with_field("LCSC PN", lcsc)
}

/// Adds a part with pins 1 and 2, between `p1` and `p2`.
pub fn between(c: &mut CircuitBuilder, name: &str, part: impl Part, p1: Node, p2: Node) {
    let part: Box<dyn Part> = Box::new(part);
    let part = c.instantiate_part(Named(name, part));
    c.connect(part["1"], p1);
    c.connect(part["2"], p2);
}

/// A film capacitor of WIMA. LCSC does not have them, and they are left out of its BOM.
pub fn film(value: &str, mpn: &str) -> impl Part {
    FilmCapacitor::new(value)
        .with_field("Manufacturer", "WIMA")
        .with_field("MPN", mpn)
        .exclude_from_bom()
}

/// A resistor of 1 % of UNI-ROYAL, the maker of those that do not matter to the sound.
pub fn uni_royal(value: &str, mpn: &str, lcsc: &str) -> impl Part {
    ordered(Resistor1206::new(value), "UNI-ROYAL", mpn, lcsc)
}

pub fn yageo(value: &str, mpn: &str, lcsc: &str) -> impl Part {
    ordered(Resistor1206::new(value), "YAGEO", mpn, lcsc)
}

/// A resistor of RESI, 0.1 %.
pub fn resi(value: &str, mpn: &str, lcsc: &str) -> impl Part {
    ordered(Resistor1206::new(value), "RESI", mpn, lcsc)
}

pub fn r_100k() -> impl Part {
    uni_royal("100k", "1206W4F1003T5E", "C17900")
}

pub fn samsung(value: &str, mpn: &str, lcsc: &str) -> impl Part {
    let part = Capacitor1206::new(value);
    ordered(part, "Samsung Electro-Mechanics", mpn, lcsc)
}

pub fn c_100n() -> impl Part {
    samsung("100nF", "CL31B104KBCNNNC", "C24497")
}

pub fn c_10u() -> impl Part {
    samsung("10uF", "CL31A106KBHNNNE", "C13585")
}

/// An electrolytic of 10 µF.
pub fn c_10u_electrolytic() -> impl Part {
    let part = Electrolytic5mm::new("10uF");
    ordered(part, "JARSON", "FZ1V100M0506", "C5260729")
}

pub fn diode(value: &str, mpn: &str, lcsc: &str) -> impl Part<Pins = DiodeSmaNodes> {
    ordered(DiodeSma::new(value), "Shikues", mpn, lcsc)
}

pub fn d_1n4004() -> impl Part<Pins = DiodeSmaNodes> {
    diode("1N4004", "1N4004G", "C433394")
}

/// Adds a diode from `a` to `k`.
pub fn diode_between(
    c: &mut CircuitBuilder,
    name: &str,
    part: impl IntoPart<Pins = DiodeSmaNodes>,
    a: Node,
    k: Node,
) {
    let diode = c.instantiate_part(Named(name, part));
    c.connect(diode.a, a);
    c.connect(diode.k, k);
}
