//! The voltage loop with the transistors, on ideal supplies: its phase margin, and what a step of the load does.
//!
//! The model of the OP07 has only one pole and that of the 2N3055 the lowest transition frequency of its datasheet, so
//! the margins are estimates.

mod common;

use common::{AUTHOR_VOLTAGE, assert_close, ground, load, name, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, SpiceNetlist, Waveform,
        analysis::{Ac, Tran},
        measure::{Signal, Threshold},
        variation::{Adjustment, Parameter, Variation},
    },
};
use linear_lab_psu::{
    output::Output,
    parts::Resistor,
    voltage_loop::{R20_OF_THE_BILL_OF_MATERIALS, R20_OF_THE_SCHEMATIC, VoltageLoop},
};

/// The voltage loop and the output at about 12 V, or 10 V with 2.2 kΩ. The loop is open for AC at the output, where the
/// source `inject` is. `step` is the current of the load over the time, besides `ohms`.
fn bench(r_upper: &'static str, esr: f64, ohms: f64, step: Vec<(f64, f64)>) -> SpiceNetlist {
    let mut c = CircuitBuilder::new();
    let voltage = c.instantiate_subcircuit(Named("voltage_loop", VoltageLoop { r_upper }));
    let output = c.instantiate_subcircuit(Named("output", Output));
    let gnd = output.gnd;
    ground(&mut c, gnd);
    for (a, b) in [
        (voltage.bus, output.bus),
        (voltage.negative, output.negative),
        (voltage.out_neg, output.out_neg),
        (voltage.drive, output.drive),
    ] {
        c.connect(a, b);
    }
    let bus = IndependentSource::voltage(29.5);
    source(&mut c, "bus", bus, output.bus, gnd);
    let negative = IndependentSource::voltage(-5.1);
    source(&mut c, "negative", negative, output.negative, gnd);
    let knob = if r_upper == R20_OF_THE_SCHEMATIC {
        0.9
    } else {
        AUTHOR_VOLTAGE
    };
    let knob = IndependentSource::voltage(10.2 * knob);
    source(&mut c, "knob", knob, voltage.knob, output.out_neg);
    let inject = IndependentSource::voltage(0.0).with_ac(1.0);
    source(&mut c, "inject", inject, voltage.out_pos, output.out_pos);
    let resistor = Resistor::new(ohms.to_string());
    load(&mut c, "load", resistor, output.out_pos, output.out_neg);
    let step = IndependentSource::current(0.0).with_waveform(Waveform::Pwl(step));
    source(&mut c, "step", step, output.out_pos, output.out_neg);
    name(&mut c, voltage.out_pos, "FEEDBACK");
    name(&mut c, output.out_pos, "OUT+");
    name(&mut c, output.out_neg, "OUT-");
    let esr = Adjustment::Offset(esr - 1e-3);
    let esr = Variation::new().with("/output/c_out", Parameter::Named("esr".into()), esr);
    to_spice(c).vary(&esr)
}

/// The phase margin in degrees.
fn phase_margin(r_upper: &'static str, esr: f64, ohms: f64) -> f64 {
    let deck = bench(r_upper, esr, ohms, vec![(0.0, 0.0)]).deck();
    let driven = deck.voltage_between("/FEEDBACK", "/OUT-").unwrap();
    let returned = deck.voltage_between("/OUT+", "/OUT-").unwrap();
    let ac = Ac::decade(100, 1.0, 10e6).probes([driven.clone(), returned.clone()]);
    let result = run(deck.analysis(&ac)).unwrap().result(&ac).unwrap();
    let gain = result.loop_gain(&returned, &driven).unwrap();
    assert!(gain.db()[0] > 60.0, "the loop does not regulate");
    gain.phase_margin().unwrap().degrees
}

const STEP: f64 = 0.1e-3;
const STEP_BACK: f64 = 2e-3;

/// The output with 0.1 A, then 1.6 A, then 0.1 A, in 10 µs each: from the first step on, and from the second one on.
fn load_step(r_upper: &'static str, esr: f64) -> [Signal; 2] {
    let edge = 10e-6;
    let step = vec![
        (0.0, 0.0),
        (STEP, 0.0),
        (STEP + edge, 1.5),
        (STEP_BACK, 1.5),
        (STEP_BACK + edge, 0.0),
    ];
    let deck = bench(r_upper, esr, 120.0, step).deck();
    let out = deck.voltage_between("/OUT+", "/OUT-").unwrap();
    let tran = Tran::new(0.5e-6, 5e-3).with_max_step(0.5e-6).probe(&out);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let out = result.signal(&out).unwrap();
    [
        out.window(STEP..STEP_BACK).unwrap(),
        out.window(STEP_BACK..).unwrap(),
    ]
}

/// The author has -190 mV and +210 mV, without series resistance in the output capacitor, and calls it critically
/// damped. It is not quite: after the second step the output goes below its voltage by nearly as much.
#[test]
fn load_step_as_the_author() {
    let [up, down] = load_step(R20_OF_THE_BILL_OF_MATERIALS, 1e-3);
    let steady = up.final_value();
    let millivolts = |value: f64| (value - steady) * 1e3;
    let (undershoot, overshoot) = (millivolts(up.min().value), millivolts(down.max().value));
    let after = down.window(down.max().at..).unwrap();
    let rebound = millivolts(after.min().value);
    let crossings = after.crossings(Threshold::either(steady + 5e-3)).len();
    let settled = down.settling_time(steady, 5e-3).unwrap() * 1e6;
    println!(
        "{undershoot:.0} mV, {overshoot:.0} mV, then {rebound:.0} mV; \
         {crossings} crossings, within 5 mV after {settled:.0} µs"
    );
    assert_close("undershoot", undershoot, -190.0, 25.0);
    assert_close("overshoot", overshoot, 210.0, 25.0);
    assert!(rebound < -100.0);
    assert!(settled < 500.0);
}

/// Which loop is stable, by the current of the load and the series resistance of the output capacitor.
#[test]
fn phase_margins() {
    for r_upper in [R20_OF_THE_BILL_OF_MATERIALS, R20_OF_THE_SCHEMATIC] {
        for esr in [1e-3, 0.1, 0.5] {
            let margins = [1000.0, 100.0, 7.0].map(|ohms| phase_margin(r_upper, esr, ohms));
            println!("R20 {r_upper}, {esr} Ω: {margins:.0?}° at 1 kΩ, 100 Ω and 7 Ω");
            let stable = r_upper == R20_OF_THE_BILL_OF_MATERIALS || esr > 0.05;
            assert_eq!(margins[1] > 0.0 && margins[2] > 0.0, stable);
        }
    }
}

/// The unstable one of them oscillates.
#[test]
fn oscillates_with_r20_of_the_schematic_and_no_series_resistance() {
    let swing = |r_upper, esr| {
        let [up, _] = load_step(r_upper, esr);
        up.window(1e-3..).unwrap().peak_to_peak()
    };
    let unstable = swing(R20_OF_THE_SCHEMATIC, 1e-3);
    println!("{unstable:.2} V peak to peak");
    assert!(unstable > 0.3);
    for (r_upper, esr) in [
        (R20_OF_THE_SCHEMATIC, 0.1),
        (R20_OF_THE_BILL_OF_MATERIALS, 1e-3),
    ] {
        let stable = swing(r_upper, esr);
        assert!(stable < 1e-3, "{r_upper}, {esr} Ω: {stable} V");
    }
}
