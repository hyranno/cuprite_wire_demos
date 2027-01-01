//! The switch of the heater: its times, its weakest case, and what its parts get compared with their maximum ratings.
//!
//! Assumed, as the original does not say it: 50 Ω of the pin of the microcontroller, which is the limit of its datasheet
//! (0.4 V at 8 mA), and 1 µH of the heater with its wires. The 24 V do not sag.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    spice::{
        IndependentSource, SpiceNetlist, Waveform,
        analysis::Tran,
        devices::Behavioral,
        measure::{Signal, Threshold},
        stress::{Quantity, StressCheck, StressReport},
        variation::Parameter,
    },
};
use reflow_hot_plate::control_board::heater_driver::HeaterDriver;
use reflow_hot_plate_bench::common::{assert_close, ground, name, run, source, to_spice};

const Q: &str = "/heater/q_heater";

/// The heater by the notes of the author, in ohms.
const COLD: f64 = 2.74;
const HOT: f64 = 4.81;

/// 100 Hz.
const PERIOD: f64 = 10e-3;

struct Bench {
    /// The part of each period in which the pin is high.
    duty: f64,
    pin_ohms: f64,
    heater: f64,
    /// Current transfer ratio of the optocoupler.
    ctr: f64,
    /// Of the MOSFET: see `models/parts.lib`.
    vto: f64,
    rd: f64,
}

impl Bench {
    fn typical() -> Self {
        Bench {
            duty: 0.5,
            pin_ohms: 50.0,
            heater: COLD,
            ctr: 2.0,
            vto: 3.88,
            rd: 4.6e-3,
        }
    }

    /// The optocoupler with the lowest ratio, and a MOSFET with the highest threshold and resistance. The threshold is
    /// 4 V at most, against about 3.1 V of a typical one.
    fn weakest() -> Self {
        Bench {
            ctr: 0.5,
            vto: 3.88 + 0.9,
            rd: 4.6e-3 + 1.3e-3,
            ..Bench::typical()
        }
    }

    fn netlist(&self) -> SpiceNetlist {
        let mut c = CircuitBuilder::new();
        let driver = c.instantiate_subcircuit(Named("heater", HeaterDriver));
        ground(&mut c, driver.gnd);
        let supply = IndependentSource::voltage(24.0);
        source(&mut c, "supply", supply, driver.v24, driver.gnd);

        let pin = c.add_node();
        let control = if self.duty < 1.0 {
            // Low, then high from the time 0.1 ms on.
            let on = self.duty * PERIOD;
            let pulse = Waveform::Pulse {
                initial: 0.0,
                pulsed: 3.3,
                delay: DELAY,
                rise: 10e-9,
                fall: 10e-9,
                width: on,
                period: PERIOD,
            };
            IndependentSource::voltage(0.0).with_waveform(pulse)
        } else {
            IndependentSource::voltage(3.3)
        };
        source(&mut c, "pin", control, pin, driver.gnd);
        let pin_ohms = format!("R1 p n {}", self.pin_ohms);
        two_pins(&mut c, "pin_r", [pin_ohms], pin, driver.control);
        let trace = [format!("R1 p m {}", self.heater), "L1 m n 1u".into()];
        two_pins(&mut c, "trace", trace, driver.heater[0], driver.heater[1]);
        name(&mut c, pin, "PIN");
        name(&mut c, driver.heater[1], "SWITCHED");

        let named = |name: &str| Parameter::Named(name.into());
        to_spice(c)
            .with_changed("/heater/opto", named("ctr"), self.ctr)
            .unwrap()
            .with_changed("/heater/q_heater", named("vto"), self.vto)
            .unwrap()
            .with_changed("/heater/q_heater", named("rd"), self.rd)
            .unwrap()
    }
}

const DELAY: f64 = 0.1e-3;

#[track_caller]
fn two_pins<const N: usize>(
    c: &mut CircuitBuilder,
    name: &str,
    lines: [String; N],
    p: Node,
    n: Node,
) {
    let part = c.instantiate_part(Named(name, Behavioral::new(["p", "n"], lines)));
    c.connect(part["p"], p);
    c.connect(part["n"], n);
}

struct Run {
    report: StressReport,
    gate: Signal,
    /// The voltage across the MOSFET.
    switched: Signal,
}

/// Two periods. The report is about the second.
fn simulate(bench: &Bench) -> Run {
    let deck = bench.netlist().deck();
    let of_the_board = |part: &str| part.starts_with("/heater/");
    let end = DELAY + 2.0 * PERIOD;
    let check = StressCheck::for_parts(deck.netlist(), of_the_board)
        .unwrap()
        .window(DELAY + PERIOD..end);
    let gate = deck.voltage("/heater/GATE").unwrap();
    let switched = deck.voltage("/SWITCHED").unwrap();
    let tran = Tran::new(1e-6, end)
        .with_max_step(5e-6)
        .probes(check.probes())
        .probes([gate.clone(), switched.clone()]);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let report = check.report(&result).unwrap();
    // The net tie is a piece of copper.
    let unrated: Vec<_> = report.unrated().iter().map(|part| &part.instance).collect();
    assert_eq!(unrated, ["/heater/tie_24v"]);
    for item in report.items() {
        println!("    {item}");
    }
    Run {
        report,
        gate: result.signal(&gate).unwrap(),
        switched: result.signal(&switched).unwrap(),
    }
}

/// Exactly these are over their limits: another one is an error, and so is one that is not any more.
fn assert_over(report: &StressReport, expected: &[(&str, Quantity)]) {
    let over: Vec<_> = report
        .violations()
        .map(|item| (item.instance.as_str(), item.quantity))
        .collect();
    assert_eq!(over, expected, "{report}");
}

fn value(report: &StressReport, part: &str, quantity: Quantity) -> f64 {
    report.get(part, quantity).unwrap().value
}

/// The time from an edge of the pin to that of the heater, at half of the 24 V.
fn delays(run: &Run) -> (f64, f64) {
    let edge = |threshold, from| {
        let window = run.switched.window(from..).unwrap();
        window.first_crossing(threshold).unwrap() - from
    };
    let on = DELAY + PERIOD;
    let off = on + 0.5 * PERIOD;
    (
        edge(Threshold::falling(12.0), on),
        edge(Threshold::rising(12.0), off),
    )
}

/// The heater follows the pin within some microseconds when it goes on and some ten when it goes off, of 10 ms.
#[test]
fn switching() {
    let run = simulate(&Bench::typical());
    let (on, off) = delays(&run);
    let gate = run.gate.max().value;
    println!(
        "on after {:.1} µs, off after {:.1} µs, gate {gate:.2} V",
        on * 1e6,
        off * 1e6
    );
    assert_over(&run.report, &[]);
    assert_close("gate", gate, 11.8, 0.3);
    assert!(on < 10e-6, "{on}");
    assert!(off < 100e-6, "{off}");
}

/// While the plate heats up, the heater stays on for a long time. R34 and R35 at the gate then get 0.14 W each, more than
/// usual resistors of their size are for. Everything else is far below its rating.
#[test]
fn full_power() {
    let run = simulate(&Bench {
        duty: 1.0,
        ..Bench::typical()
    });
    let (r34, r35) = ("/heater/r_gate_on", "/heater/r_gate_off");
    assert_over(
        &run.report,
        &[(r35, Quantity::Power), (r34, Quantity::Power)],
    );
    for part in [r34, r35] {
        assert_close(part, value(&run.report, part, Quantity::Power), 0.14, 0.01);
    }
    // The supply of the original is for 5 A.
    let current = value(&run.report, Q, Quantity::RmsCurrent);
    assert_close("cold heater", current, 8.7, 0.1);
    assert_close("MOSFET", value(&run.report, Q, Quantity::Power), 0.55, 0.1);
}

/// The author has 5 A from 24 V for the hot heater.
#[test]
fn hot_heater() {
    let run = simulate(&Bench {
        duty: 1.0,
        heater: HOT,
        ..Bench::typical()
    });
    let current = value(&run.report, Q, Quantity::RmsCurrent);
    assert_close("hot heater", current, 5.0, 0.05);
}

/// The original has no rank in the order number of the optocoupler, so its ratio may be as low as 50 %. The gate then gets
/// only about 7 V instead of 12 V, which is still enough for the MOSFET, whatever its threshold is.
#[test]
fn weakest_parts() {
    let run = simulate(&Bench {
        duty: 1.0,
        ..Bench::weakest()
    });
    let gate = run.gate.final_value();
    let drop = run.switched.final_value();
    println!("gate {gate:.2} V, {:.0} mV across the MOSFET", drop * 1e3);
    assert!(gate > 6.0 && gate < 8.0, "{gate}");
    assert!(drop < 0.15, "{drop}");
    let opto = value(&run.report, "/heater/opto", Quantity::Power);
    assert!(opto < 0.2, "{opto}");
    assert!(value(&run.report, Q, Quantity::Power) < 1.5);
}

/// In reset the pin (PB4, `NJTRST`) has a pull-up of 30 kΩ or more to 3.3 V. Even the best optocoupler does not switch
/// the heater on with it.
#[test]
fn off_during_reset() {
    let run = simulate(&Bench {
        duty: 1.0,
        pin_ohms: 30e3,
        ctr: 6.0,
        ..Bench::typical()
    });
    let gate = run.gate.final_value();
    println!("gate {gate:.2} V");
    // The lowest threshold of the datasheet is 2 V.
    assert!(gate < 1.0, "{gate}");
}

/// The LED of the optocoupler loads the pin with 13 mA to 20 mA. The pin is for 25 mA at most.
#[test]
fn current_of_the_pin() {
    for (pin_ohms, expected) in [(50.0, 13.5), (0.0, 19.9)] {
        let run = simulate(&Bench {
            duty: 1.0,
            // ngspice does not take a resistor of 0 Ω.
            pin_ohms: f64::max(pin_ohms, 1e-3),
            ..Bench::typical()
        });
        let r_opto = value(&run.report, "/heater/r_opto", Quantity::Power);
        let milliamperes = (r_opto / 100.0).sqrt() * 1e3;
        println!("{pin_ohms} Ω: {milliamperes:.1} mA");
        assert_close("pin", milliamperes, expected, 0.3);
    }
}
