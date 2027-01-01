//! The soil moisture (the area `Parasitic capacitor sensing` of the schematic, and `Fast discharge` below it).
//!
//! Two areas of copper on the board are a capacitor, and the soil around them makes it larger the wetter it is. They are not
//! parts: only the net `electrode` leads to one of them, and the other one is GND.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{
    parts::{Ll4148, Mmbt3906, between, capacitor, resistor, test_pad},
    signals::Soil,
};

#[derive(Interface)]
pub struct SoilPorts<T = Node> {
    pub gnd: T,
    pub signals: Soil<T>,
    /// The copper in the soil.
    pub electrode: T,
}

/// The PWM charges the electrode through a resistor, which takes longer with more capacitance, and so the peak is lower. The
/// diode and its capacitor hold the peak for the ADC.
#[derive(Debug, Clone)]
pub struct SoilSensor;

impl SubcircuitGenerator for SoilSensor {
    type Options = ();
    type Interface = SoilPorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: SoilPorts) {
        let SoilPorts { gnd, electrode, .. } = ports;
        let Soil { pwm, level } = ports.signals;
        between(c, "r_charge", resistor("10k"), pwm, electrode);

        // Empties the electrode quickly while the PWM is low.
        let discharge = c.instantiate_part(Named("discharge", Mmbt3906::new()));
        between(c, "r_base", resistor("10k"), discharge.base, pwm);
        c.connect(discharge.emitter, electrode);
        c.connect(discharge.collector, gnd);

        let peak = c.instantiate_part(Named("d_peak", Ll4148::new()));
        c.connect(peak.a, electrode);
        c.connect(peak.k, level);
        between(c, "c_peak", capacitor("1n"), level, gnd);
        between(c, "r_peak", resistor("1M"), level, gnd);

        test_pad(c, "tp_electrode", "CPARA", electrode);
        test_pad(c, "tp_pwm", "PWM", pwm);
    }
}
