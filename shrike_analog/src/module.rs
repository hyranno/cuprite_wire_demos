//! The Shrike Lite, which plugs into the board: which pin has which function.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    subcircuit::{Interface, SubcircuitGenerator},
};

use crate::{parts::ShrikeLite, signals::AdcLoop};

#[derive(Interface)]
pub struct ModulePorts<T = Node> {
    /// 3.3 V. The module supplies the board.
    pub v3: T,
    pub gnd: T,
    /// Digital inputs, GPIO22 to GPIO29 of the RP2040.
    pub inputs: [T; 8],
    /// Digital outputs, GPIO14 to GPIO21 of the RP2040.
    pub outputs: [T; 8],
    /// Low when the switch is on. The RP2040 reads them when it starts.
    pub modes: [T; 2],
    /// Pulses from the FPGA, whose mean is the output voltage.
    pub dac_pulses: [T; 2],
    pub adc_loops: [AdcLoop<T>; 2],
}

/// Pins of the module that nothing is connected to, by the numbers of their pads.
const UNUSED_PINS: [&str; 17] = [
    "A1", "B1", // VUSB
    "A5", "A6", "A7", "A9", "A10", // GPIO7 to GPIO11
    "A14", "A15", // F17 and F18 of the FPGA, which the module connects to GPIO15 and GPIO14
    "A16", "A17", "A18", "A19", // F0, F1, F2 and F7
    "P1", "P2", // 3.3 V of the PMOD connector: the board takes it from A2 and B2
    "P11", "P12", // F15 and F14
];

#[derive(Debug, Clone)]
pub struct Module;

impl SubcircuitGenerator for Module {
    type Options = ();
    type Interface = ModulePorts;
    type ProbePoints = ();

    fn construct_subcircuit(&self, _options: &(), c: &mut CircuitBuilder, ports: ModulePorts) {
        let m = c.instantiate_part(Named("shrike", ShrikeLite::new()));
        for pin in [m.v3_a, m.v3_b] {
            c.connect(pin, ports.v3);
        }
        for pin in [
            m.gnd_a8, m.gnd_a13, m.gnd_b7, m.gnd_b13, m.gnd_b19, m.gnd_p3, m.gnd_p4,
        ] {
            c.connect(pin, ports.gnd);
        }
        for pin in UNUSED_PINS {
            c.no_connect(m[pin]);
        }

        let inputs = [
            m.gp22, m.gp23, m.gp24, m.gp25, m.gp26, m.gp27, m.gp28, m.gp29,
        ];
        let outputs = [
            m.gp14, m.gp15, m.gp16, m.gp17, m.gp18, m.gp19, m.gp20, m.gp21,
        ];
        c.connect_pins(inputs, ports.inputs);
        c.connect_pins(outputs, ports.outputs);
        c.connect_pins([m.gp5, m.gp6], ports.modes);

        c.connect_pins([m.f9, m.f8], ports.dac_pulses);
        let [first, second] = ports.adc_loops;
        c.connect(m.f10, first.comparator);
        c.connect(m.f11, first.feedback);
        c.connect(m.f13, second.comparator);
        c.connect(m.f12, second.feedback);
    }
}
