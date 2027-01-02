//! The supply of the analog parts, and the reference of the ADCs.

use cuprite_wire::{
    circuit::{CircuitBuilder, Node, SharedPart},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::parts::{FerriteBead, TestPad, between, capacitor, precise_resistor, test_point};

#[derive(Interface)]
pub struct SupplyPorts<T = Node> {
    /// 3.3 V from the module.
    pub v3: T,
    pub gnd: T,
    /// The same after a ferrite bead.
    pub v3_analog: T,
    /// Half of `v3_analog`.
    pub vref: T,
}

#[derive(Debug, Clone)]
pub struct AnalogSupply {
    pub amplifiers: SharedPart,
    pub comparators: SharedPart,
}

/// The units of the chips that are their supply pins.
const AMPLIFIER_SUPPLY: u32 = 5;
const COMPARATOR_SUPPLY: u32 = 3;

impl SubcircuitGenerator for AnalogSupply {
    type Options = ();
    type Interface = SupplyPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: SupplyPorts) {
        let SupplyPorts {
            v3,
            gnd,
            v3_analog,
            vref,
        } = ports;
        between(c, "ferrite", FerriteBead::new(), v3, v3_analog);
        // For ERC, a ferrite bead passes no supply on.
        c.power_flag(v3_analog);
        between(c, "c_bulk", capacitor("1uF"), v3_analog, gnd);

        let amplifiers = c.place_unit(&self.amplifiers, AMPLIFIER_SUPPLY);
        c.connect(amplifiers["vdd"], v3_analog);
        c.connect(amplifiers["vss"], gnd);
        between(c, "c_amplifiers", capacitor("100nF"), v3_analog, gnd);
        let comparators = c.place_unit(&self.comparators, COMPARATOR_SUPPLY);
        c.connect(comparators["vcc"], v3_analog);
        c.connect(comparators["gnd"], gnd);
        between(c, "c_comparators", capacitor("100nF"), v3_analog, gnd);

        between(c, "r_ref_top", precise_resistor("10k"), v3_analog, vref);
        between(c, "r_ref_bottom", precise_resistor("10k"), vref, gnd);
        between(c, "c_ref", capacitor("100nF"), vref, gnd);

        test_point(c, "tp_v3_analog", TestPad::new("3V3_A"), v3_analog);
        test_point(c, "tp_vref", TestPad::new("VREF_1V65"), vref);
    }
}
