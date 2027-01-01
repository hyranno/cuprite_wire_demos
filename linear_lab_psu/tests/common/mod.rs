//! What the simulations share: the board with the parts that are outside of it. The models are in `models/parts.lib`,
//! with their limits.
#![allow(dead_code)] // Not every test uses all of it.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    parts::Part,
    spice::{
        IndependentSource, Simulation, SpiceDeck, SpiceNetlist, Waveform,
        analysis::{Probe, Tran},
        devices::Behavioral,
        variation::Parameter,
    },
};
use linear_lab_psu::{
    circuit,
    connectors::Knob,
    parts::{Resistor, between},
};

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// The peak voltage of the transformer in the simulation of the author, 25.6 V RMS. With the 0.6 Ω in series.
pub const AUTHOR_MAINS: f64 = 36.2;
/// That of the prototype without load: 26.0 V RMS, measured.
pub const PROTOTYPE_MAINS: f64 = 36.77;

/// The setting of the voltage knob for 12.17 V, the voltage of most tests of the author.
pub const AUTHOR_VOLTAGE: f64 = 0.39;

/// R20 (`/voltage_loop/r_upper`) in ohms, as in the schematic of the original and in the code.
pub const R20_OF_THE_SCHEMATIC: f64 = 2.2e3;
/// R20 as in the other documents of the original, and most likely in its prototype: see `differences.md`.
pub const R20_OF_THE_BILL_OF_MATERIALS: f64 = 56e3;

/// What is connected to the output.
pub enum Load {
    Open,
    Resistor(f64),
    /// Ohms, linear between the points `(seconds, ohms)`.
    Ramp((f64, f64), (f64, f64)),
    /// Amperes at the points `(seconds, amperes)`.
    Current(Vec<(f64, f64)>),
}

/// The board on a transformer of 50 Hz, with both knobs and a load.
pub struct Bench {
    pub mains: f64,
    /// The wipers: 0 is the lower end, 1 the upper one.
    pub voltage: f64,
    pub current: f64,
    pub load: Load,
    pub r20: f64,
    /// The Zener voltage of the reference at 5 mA.
    pub zener: f64,
    /// The series resistance of the output capacitor. It is not known: small ones of 47 µF have some tenths of an ohm.
    pub esr: f64,
}

/// At 1.1 mA it gives the author's 5.1 V: a reference of 10.2 V.
pub const AUTHOR_ZENER: f64 = 5.293;

impl Bench {
    /// The conditions of the author, without load and with the highest current limit.
    pub fn author() -> Self {
        Bench {
            mains: AUTHOR_MAINS,
            voltage: AUTHOR_VOLTAGE,
            current: 1.0,
            load: Load::Open,
            r20: R20_OF_THE_BILL_OF_MATERIALS,
            zener: AUTHOR_ZENER,
            esr: 1e-3,
        }
    }

    pub fn netlist(self) -> SpiceNetlist {
        let (mut c, ports) = circuit();
        let mains =
            IndependentSource::voltage(0.0).with_waveform(Waveform::sin(0.0, self.mains, 50.0));
        let secondary = c.add_node();
        source(&mut c, "mains", mains, secondary, ports.ac2);
        load(
            &mut c,
            "mains_r",
            Resistor::new("0.6"),
            secondary,
            ports.ac1,
        );
        knob(&mut c, "voltage", ports.voltage, self.voltage);
        knob(&mut c, "current", ports.current, self.current);
        let (p, n) = (ports.out_pos, ports.out_neg);
        match self.load {
            Load::Open => {}
            Load::Resistor(ohms) => load(&mut c, "load", resistor(ohms), p, n),
            Load::Ramp((start, from), (stop, to)) => {
                let slope = (to - from) / (stop - start);
                let ohms = format!("{from} + {slope}*(min({stop}, max({start}, time)) - {start})");
                let ramp = Behavioral::new(["p", "n"], [format!("B1 p n I = V(p,n)/({ohms})")]);
                let ramp = c.instantiate_part(Named("load", ramp));
                c.connect(ramp["p"], p);
                c.connect(ramp["n"], n);
            }
            Load::Current(points) => {
                let current = IndependentSource::current(0.0).with_waveform(Waveform::Pwl(points));
                source(&mut c, "load", current, p, n);
            }
        }
        let zener = Parameter::Named("vz".into());
        with_loop_values(to_spice(c), self.r20, self.esr)
            .with_changed("/reference/d_zener", zener, self.zener)
            .unwrap()
    }
}

/// The netlist with another R20 and another series resistance of the output capacitor.
pub fn with_loop_values(netlist: SpiceNetlist, r20: f64, esr: f64) -> SpiceNetlist {
    netlist
        .with_changed("/voltage_loop/r_upper", Parameter::Value, r20)
        .unwrap()
        .with_changed("/output/c_out", Parameter::Named("esr".into()), esr)
        .unwrap()
}

/// A potentiometer of 10 kΩ, as two resistors.
#[track_caller]
fn knob(c: &mut CircuitBuilder, name: &str, knob: Knob, position: f64) {
    let part = |share: f64| resistor((10e3 * share).max(1.0));
    let (upper, lower) = (part(1.0 - position), part(position));
    load(
        c,
        &format!("knob_{name}_upper"),
        upper,
        knob.top,
        knob.wiper,
    );
    load(
        c,
        &format!("knob_{name}_lower"),
        lower,
        knob.wiper,
        knob.bottom,
    );
}

fn resistor(ohms: f64) -> impl Part {
    Resistor::new(ohms.to_string())
}

/// The last five periods of the mains of a run of 0.4 s from power-on: the board is steady long before.
pub fn steady() -> Tran {
    Tran::new(50e-6, 0.4).with_start(0.3).with_max_step(50e-6)
}

/// The voltage between the terminals of the output.
pub fn output(deck: &SpiceDeck) -> Probe {
    deck.voltage_between("/OUT+", "/OUT-").unwrap()
}

/// Every part must have a model, and nothing may be odd about the netlist.
pub fn to_spice(bench: CircuitBuilder) -> SpiceNetlist {
    let spice = bench.build(&()).to_netlist().unwrap().to_spice().unwrap();
    assert!(spice.warnings().is_empty(), "{:?}", spice.warnings());
    spice
}

/// Runs ngspice, and takes a warning as an error.
pub fn run(deck: SpiceDeck) -> Result<Simulation, Error> {
    let simulation = deck.run()?;
    match simulation.warnings() {
        [] => Ok(simulation),
        warnings => Err(format!("{warnings:?} {:?}", simulation.warning_nodes()).into()),
    }
}

#[track_caller]
pub fn ground(c: &mut CircuitBuilder, node: Node) {
    c.label(node, NetLabel::global("GND"));
}

#[track_caller]
pub fn name(c: &mut CircuitBuilder, node: Node, name: &str) {
    c.label(node, NetLabel::local(name));
}

#[track_caller]
pub fn source(c: &mut CircuitBuilder, name: &str, source: IndependentSource, p: Node, n: Node) {
    let source = c.instantiate_part(Named(name, source));
    c.connect(source[IndependentSource::P], p);
    c.connect(source[IndependentSource::N], n);
}

/// A part of the test bench with pins 1 and 2.
#[track_caller]
pub fn load(c: &mut CircuitBuilder, name: &str, part: impl Part, p1: Node, p2: Node) {
    between(c, name, part, p1, p2);
}

pub fn assert_close(what: &str, value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value}, expected {expected} ± {tolerance}"
    );
}
