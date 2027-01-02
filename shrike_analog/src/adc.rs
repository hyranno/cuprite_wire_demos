//! The analog half of an ADC. The other half is in the FPGA, and the two are one feedback loop.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node, SharedPart},
    naming::NetLabel,
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{
        D1n4148w, SmallTestPad, TestPad, between, c0g_capacitor, esd_protection, precise_resistor,
        resistor, test_point,
    },
    signals::AdcLoop,
};

#[derive(Interface)]
pub struct AdcPorts<T = Node> {
    /// The supply of the module, before the ferrite bead.
    pub v3: T,
    pub gnd: T,
    /// Half of the supply.
    pub vref: T,
    /// 0 V to 3.3 V.
    pub input: T,
    pub signals: AdcLoop<T>,
}

/// The FPGA keeps the integrator at the reference: its pulses take away the current that the input brings. So the
/// share of the time that they are low is the input voltage, relative to the supply.
#[derive(Debug, Clone)]
pub struct AdcChannel {
    /// The number in the texts of the test points.
    pub channel: usize,
    /// The MCP6004, and which of its units is the buffer here.
    pub amplifiers: SharedPart,
    pub buffer_unit: u32,
    /// The TLV3202, and its unit.
    pub comparators: SharedPart,
    pub comparator_unit: u32,
}

impl SubcircuitGenerator for AdcChannel {
    type Options = ();
    type Interface = AdcPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: AdcPorts) {
        let AdcPorts {
            v3,
            gnd,
            vref,
            input,
            ..
        } = ports;
        let AdcLoop {
            comparator,
            feedback,
        } = ports.signals;

        // Without a source, the input is 0 V.
        between(c, "r_bias", resistor("1M"), input, gnd);
        esd_protection(c, "d_esd", input, gnd);

        // 16 kHz. The resistor also limits the current through the diode, if the input is above the supply.
        let buffer = c.place_unit(&self.amplifiers, self.buffer_unit);
        let filtered = buffer["in_p"];
        between(c, "r_filter", resistor("10k"), input, filtered);
        between(c, "c_filter", c0g_capacitor("1nF"), filtered, gnd);
        let clamp = c.instantiate_part(Named("d_clamp", D1n4148w::new()));
        c.connect(clamp.a, filtered);
        c.connect(clamp.k, v3);
        c.sim_alias(filtered, "FILTERED");
        c.sim_alias(buffer["out"], "BUFFERED");
        c.connect(buffer["in_n"], buffer["out"]);

        // Equal resistors from the input and from the feedback, so the full range is that of the supply.
        let compare = c.place_unit(&self.comparators, self.comparator_unit);
        let integrator = compare["in_n"];
        c.label(integrator, NetLabel::local("VINT"));
        let equal = || precise_resistor("47k");
        between(c, "r_input", equal(), buffer["out"], integrator);
        between(c, "r_feedback", equal(), feedback, integrator);
        between(c, "c_integrator", c0g_capacitor("1nF"), integrator, gnd);
        c.connect(compare["in_p"], vref);
        between(c, "r_out", resistor("33"), compare["out"], comparator);

        let n = self.channel;
        let pad = |signal: &str| TestPad::new(format!("ADC{n}_{signal}"));
        test_point(c, "tp_input", pad("IN"), input);
        test_point(c, "tp_feedback", pad("FB"), feedback);
        test_point(c, "tp_comparator", pad("CMP"), comparator);
        let small = SmallTestPad::new(format!("ADC{n}_VINT"));
        test_point(c, "tp_integrator", small, integrator);
    }
}
