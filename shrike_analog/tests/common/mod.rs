//! What the simulations share: the whole board, with sources in place of the module. The models are in `models/parts.lib`, with
//! their limits.
#![allow(dead_code)] // Not every test uses all of it.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    netlist::DenyOptions,
    spice::{
        IndependentSource, Simulation, SimulationError, SpiceDeck, SpiceNetlist, Waveform,
        devices::{Capacitor, Resistor},
        variation::Parameter,
    },
};
use shrike_analog::BoardPorts;

/// The supply of the module.
pub const V3V3: f64 = 3.3;
/// A clock of the FPGA, 50 MHz.
pub const CLOCK: f64 = 20e-9;
/// A pin of the FPGA (Renesas R19DS0120EU0106, page 17, push-pull 1x): at most 0.077 V are lost at 2 mA when it is low, and 0.086 V
/// when it is high. There is no typical value.
pub const PIN_OHMS: f64 = 40.0;
/// Shorter than a real one. After every corner of a source ngspice makes a step with the less exact method of Euler, and with 1 ns this moved the
/// mean of 25 MHz by 10 mV.
pub const EDGE: f64 = 2e-11;

/// The board with 3.3 V, and every signal of the module that no test drives held at 0 V.
pub struct Bench {
    pub c: CircuitBuilder,
    pub ports: BoardPorts,
}

impl Bench {
    pub fn new() -> Self {
        Self::with_supply(IndependentSource::voltage(V3V3))
    }

    pub fn with_supply(supply: IndependentSource) -> Self {
        let (mut c, ports) = shrike_analog::circuit();
        let (v3, gnd) = (ports.module.v3, ports.module.gnd);
        source(&mut c, "supply", supply, v3, gnd);
        let digital = ports.module.inputs.iter().chain(&ports.module.outputs);
        for (i, node) in digital.enumerate() {
            resistor(&mut c, &format!("digital{i}"), 1e6, *node, gnd);
        }
        for (i, adc) in ports.adcs.iter().enumerate() {
            let signal = adc.signals.comparator;
            capacitor(&mut c, &format!("pin_comparator{i}"), 3e-12, signal, gnd);
        }
        Self { c, ports }
    }

    /// A source between a node and the ground.
    #[track_caller]
    pub fn drive(&mut self, name: &str, volts: IndependentSource, node: Node) {
        source(&mut self.c, name, volts, node, self.ports.module.gnd);
    }

    /// A source behind the resistance of a pin of the FPGA.
    #[track_caller]
    pub fn pin(&mut self, name: &str, volts: IndependentSource, node: Node) {
        let inside = self.c.add_node();
        self.drive(name, volts, inside);
        resistor(&mut self.c, &format!("{name}_ohms"), PIN_OHMS, inside, node);
    }

    /// Holds the signals of the FPGA to both ADCs at 0 V.
    pub fn idle_adcs(&mut self) {
        for i in 0..2 {
            let node = self.ports.adcs[i].signals.feedback;
            self.pin(
                &format!("idle_adc{i}"),
                IndependentSource::voltage(0.0),
                node,
            );
        }
    }

    pub fn idle_dac(&mut self, i: usize) {
        let node = self.ports.dacs[i].pulses;
        self.pin(
            &format!("idle_dac{i}"),
            IndependentSource::voltage(0.0),
            node,
        );
    }

    /// Every part must have a model or be left out on purpose, and nothing may be odd about the netlist.
    pub fn into_spice(self) -> SpiceNetlist {
        to_spice(self.c)
    }
}

pub fn to_spice(bench: CircuitBuilder) -> SpiceNetlist {
    let netlist = bench.build(&()).to_netlist().unwrap();
    let netlist = netlist.deny_warnings(&DenyOptions::default()).unwrap();
    netlist.to_spice().unwrap().deny_warnings().unwrap()
}

/// Runs ngspice, and takes a warning as an error.
pub fn run(deck: SpiceDeck) -> Result<Simulation, SimulationError> {
    deck.run()?.deny_warnings()
}

/// The same for an analysis of small signals. ngspice takes the switches of the comparators as open there, which does not
/// matter: nothing that these tests look at comes after a comparator.
pub fn run_ac(deck: SpiceDeck) -> Simulation {
    let simulation = deck.run().unwrap();
    let mut warnings = simulation.warnings().iter();
    let unexpected = warnings.find(|text| !text.contains("takes a switch as open"));
    assert_eq!(unexpected, None);
    simulation
}

/// Changes a parameter of the models of these parts.
pub fn change<'a>(
    mut netlist: SpiceNetlist,
    parts: impl IntoIterator<Item = &'a str>,
    name: &str,
    value: f64,
) -> SpiceNetlist {
    for part in parts {
        let parameter = Parameter::Named(name.into());
        netlist = netlist.with_changed(part, parameter, value).unwrap();
    }
    netlist
}

/// The output of `sigma_delta_dac.v` for a code: a carry of its sum of 16 bits. Only for codes that divide 65536, or are
/// that far from it: then the pulses are one clock wide and have a fixed period. `skew` makes every pulse longer: how much later
/// the falling edge comes than the rising one.
pub fn pulses(code: u32, skew: f64) -> Waveform {
    let (rest, initial, pulsed) = if code <= 0x8000 {
        (code, 0.0, V3V3)
    } else {
        (0x1_0000 - code, V3V3, 0.0)
    };
    assert!(rest.is_power_of_two(), "{code:#x}");
    let longer = if pulsed > initial { skew } else { -skew };
    Waveform::Pulse {
        initial,
        pulsed,
        delay: CLOCK,
        rise: EDGE,
        fall: EDGE,
        width: CLOCK - EDGE + longer,
        period: f64::from(0x1_0000 / rest) * CLOCK,
    }
}

/// The voltage that a code stands for.
pub fn volts(code: u32) -> f64 {
    V3V3 * f64::from(code) / 65536.0
}

#[track_caller]
pub fn ground(c: &mut CircuitBuilder, node: Node) {
    c.label(node, NetLabel::global("GND"));
}

#[track_caller]
pub fn source(c: &mut CircuitBuilder, name: &str, source: IndependentSource, p: Node, n: Node) {
    let pins = [(IndependentSource::P, p), (IndependentSource::N, n)];
    c.instantiate_connected(Named(name, source), pins);
}

#[track_caller]
pub fn resistor(c: &mut CircuitBuilder, name: &str, ohms: f64, p: Node, n: Node) {
    let part = Resistor::new(ohms);
    c.instantiate_connected(Named(name, part), [(Resistor::P, p), (Resistor::N, n)]);
}

#[track_caller]
pub fn capacitor(c: &mut CircuitBuilder, name: &str, farads: f64, p: Node, n: Node) {
    let part = Capacitor::new(farads);
    c.instantiate_connected(Named(name, part), [(Capacitor::P, p), (Capacitor::N, n)]);
}

#[track_caller]
pub fn assert_close(what: &str, value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value}, expected {expected} ± {tolerance}"
    );
}
