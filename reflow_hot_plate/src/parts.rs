//! Part types, generated from the KiCad libraries at compile time.
//!
//! The footprints of `Local_Library` are not in this repository (see `NOTICE`), so their pads are listed.

use cuprite_wire::{
    kicad_part,
    parts::{Part, PartExt},
};

kicad_part! {
    pub struct Resistor0603 {
        symbol: "Device:R_Small",
        footprint: "Resistor_SMD:R_0603_1608Metric",
        value: param,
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

/// The part with its order number, in the field that the original has for it.
pub fn ordered<P: Part>(part: P, component: &str) -> impl Part<Pins = P::Pins> {
    part.with_field("Component", component)
}
