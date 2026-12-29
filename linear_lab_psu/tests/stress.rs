//! What the parts get, compared with their maximum ratings (`ratings` in `src/parts.rs`). The ratings of the 2N3055 and
//! the BD139 are for a case at 25 °C: whether the heatsinks are large enough is not checked here.
//!
//! The mains are those of the prototype, where every voltage and the heat are higher than in the simulation of the author.

mod common;

use common::{AUTHOR_VOLTAGE, Bench, Load, PROTOTYPE_MAINS, assert_close, run, steady};
use cuprite_wire::spice::{
    measure::Signal,
    stress::{Quantity, StressCheck, StressReport},
};

struct Stressed {
    report: StressReport,
    /// Compared with the 36 V that the datasheet of the OP07 recommends at most, not with the 44 V that destroy it.
    recommended: StressReport,
    /// The current of C1.
    ripple: Signal,
}

fn simulate(mains: f64, voltage: f64, load: Load) -> Stressed {
    let bench = Bench {
        mains,
        voltage,
        load,
        ..Bench::author()
    };
    let deck = bench.netlist().deck();
    // Those of the test bench are not in a block.
    let on_the_board = |part: &str| part.matches('/').count() == 2;
    let is_op_amp = |part: &str| part.ends_with("/amp");
    let check = StressCheck::for_parts(deck.netlist(), on_the_board).unwrap();
    let recommended = StressCheck::for_parts(deck.netlist(), is_op_amp)
        .unwrap()
        .derating(36.0 / 44.0);
    let ripple = deck.device_parameter("/supply/c_bulk", "i").unwrap();
    let tran = steady()
        .probes(check.probes())
        .probes(recommended.probes())
        .probes([ripple.clone()]);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let report = check.report(&result).unwrap();
    for item in report.items().iter().filter(|item| item.ratio() > 0.5) {
        println!("{item}");
    }
    // Every part of the board has a rating, but for the LED: the original does not say which one it is.
    let unrated: Vec<_> = report.unrated().iter().map(|part| &part.instance).collect();
    assert_eq!(unrated, ["/current_loop/led"]);
    Stressed {
        report,
        recommended: recommended.report(&result).unwrap(),
        ripple: result.signal(&ripple).unwrap(),
    }
}

fn load_of_3_a() -> Load {
    Load::Current(vec![(0.0, 0.0), (0.1, 0.0), (0.15, 3.0)])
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

const U2: &str = "/current_loop/amp";
const U3: &str = "/voltage_loop/amp";

/// The highest voltages. U2 and U3 have more than recommended across them, U1 has not.
#[test]
fn no_load() {
    let stressed = simulate(PROTOTYPE_MAINS, 1.0, Load::Open);
    assert_over(&stressed.report, &[]);
    let supplies = [(U2, Quantity::Voltage), (U3, Quantity::Voltage)];
    assert_over(&stressed.recommended, &supplies);
    let supply = value(&stressed.report, U3, Quantity::Voltage);
    assert_close("supply of U3", supply, 40.5, 0.3);
}

/// The nominal current, at 12.17 V.
#[test]
fn nominal_current() {
    let stressed = simulate(PROTOTYPE_MAINS, AUTHOR_VOLTAGE, load_of_3_a());
    assert_over(&stressed.report, &[]);
    let ripple = stressed.ripple.rms();
    println!("ripple current of C1: {ripple:.2} A RMS");
    // Not compared with a rating: the original does not say which capacitor it is.
    assert_close("ripple current of C1", ripple, 4.2, 0.2);
}

/// The highest current limit into a short circuit. RS1, for 5 W, is the only part over its rating.
#[test]
fn short_circuit() {
    let stressed = simulate(PROTOTYPE_MAINS, 1.0, Load::Resistor(0.5));
    assert_over(&stressed.report, &[("/output/r_shunt", Quantity::Power)]);
    let power = |part| value(&stressed.report, part, Quantity::Power);
    let (shunt, pass) = (power("/output/r_shunt"), power("/output/pass"));
    println!("ripple current of C1: {:.2} A RMS", stressed.ripple.rms());
    assert_close("RS1", shunt, 7.1, 0.2);
    assert_close("2N3055", pass, 85.8, 3.0);
}

/// Mains 10 % above those of the prototype, which is within the tolerance of a public network if it was measured at 230 V.
/// U2 and U3 then reach the 44 V that destroy an OP07.
#[test]
fn high_mains() {
    let stressed = simulate(1.1 * PROTOTYPE_MAINS, 1.0, Load::Open);
    for part in [U2, U3] {
        let supply = value(&stressed.report, part, Quantity::Voltage);
        assert_close(part, supply, 44.2, 0.3);
    }
    // Not decided here on which side of the 44 V they are, but nothing else is over its rating.
    let mut others = stressed
        .report
        .violations()
        .filter(|item| ![U2, U3].contains(&item.instance.as_str()));
    assert!(others.next().is_none(), "{}", stressed.report);
}
