//! The current loop: how it takes over from the voltage loop, its range, and the heat in a short circuit.

mod common;

use common::{Bench, Load, assert_close, output, run, steady};
use cuprite_wire::spice::{analysis::Tran, measure::Threshold};

/// RS1.
const SHUNT: f64 = 0.47;

/// The load goes from 20 Ω to 1 Ω in 150 ms. The author sees the current reach 1.90 A, settle at 1.77 A, and the LED
/// get 5.5 mA to 6 mA.
#[test]
fn takes_over_from_the_voltage_loop() {
    let bench = Bench {
        current: 0.495,
        load: Load::Ramp((0.21, 20.0), (0.36, 1.0)),
        ..Bench::author()
    };
    let deck = bench.netlist().deck();
    let shunt = deck.voltage("/OUT-").unwrap();
    let out = output(&deck);
    let led = deck.device_parameter("/current_loop/led", "id").unwrap();
    let tran = Tran::new(20e-6, 0.4)
        .with_start(0.2)
        .with_max_step(20e-6)
        .probes([shunt.clone(), out.clone(), led.clone()]);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let [shunt, out, led] = [shunt, out, led].map(|probe| result.signal(&probe).unwrap());
    let peak = shunt.max();
    let settled = shunt.window(0.37..).unwrap().average() / SHUNT;
    let on = led.first_crossing(Threshold::rising(2e-3)).unwrap();
    let lit = led.window(0.37..).unwrap();
    println!(
        "peak {:.2} A, then {settled:.2} A; LED {:.1} mA to {:.1} mA, {:.1} ms before the peak",
        peak.value / SHUNT,
        lit.min().value * 1e3,
        lit.max().value * 1e3,
        (peak.at - on) * 1e3,
    );
    assert_close("peak", peak.value / SHUNT, 1.90, 0.05);
    assert_close("settled", settled, 1.77, 0.02);
    assert_close("voltage before", out.value_at(0.205).unwrap(), 12.23, 0.02);
    assert!(led.window(..0.21).unwrap().max().value < 1e-6);
    assert!(lit.min().value > 5e-3 && lit.max().value < 6.5e-3);
}

/// Through the shunt with 0.5 Ω at the output, and the power of the 2N3055 (average, peak).
fn short_circuit(knob: f64) -> (f64, f64, f64) {
    let bench = Bench {
        current: knob,
        load: Load::Resistor(0.5),
        ..Bench::author()
    };
    let deck = bench.netlist().deck();
    let shunt = deck.voltage("/OUT-").unwrap();
    let power = deck.device_parameter("/output/pass", "p").unwrap();
    let tran = steady().probes([shunt.clone(), power.clone()]);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let power = result.signal(&power).unwrap();
    let current = result.signal(&shunt).unwrap().average() / SHUNT;
    (current, power.average(), power.max().value)
}

/// The author calculates 3.30 A at the most, for a reference of 10.2 V above GND. But the reference is above the
/// negative output, which the shunt lifts by up to 1.8 V: the more current, the higher the limit.
#[test]
fn highest_limit_is_above_the_calculated_one() {
    let (current, average, peak) = short_circuit(1.0);
    // The share of the divider R12, REG. I and R8.
    let share = 10_033.0 / 66_033.0;
    let calculated = 10.2 * share / SHUNT;
    let with_the_shunt = calculated / (1.0 - share);
    let shunt = current * current * SHUNT;
    println!(
        "{current:.2} A ({calculated:.2} A without the shunt, {with_the_shunt:.2} A with it); \
         2N3055 {average:.1} W, peak {peak:.1} W; shunt {shunt:.1} W"
    );
    assert_close("limit", current, with_the_shunt, 0.05);
    // The author: 80.5 W, peak 89.1 W.
    assert_close("average", average, 80.5, 4.0);
    assert_close("peak", peak, 89.1, 4.0);
    // RS1 is a 5 W part.
    assert!(shunt > 5.0);
}

#[test]
fn lowest_limit() {
    let (current, average, _) = short_circuit(0.0);
    println!("{:.0} mA, 2N3055 {average:.2} W", current * 1e3);
    assert!(current > 0.0 && current < 0.02);
}

/// 3 A, the nominal limit, is at about four fifths of the knob.
#[test]
fn limit_of_3_a() {
    let (current, average, _) = short_circuit(0.79);
    println!("{current:.2} A, 2N3055 {average:.1} W");
    assert_close("limit", current, 3.0, 0.05);
}
