//! The whole loop: the firmware switches the heater, the plate gets hot, and the firmware reads its sensors. The bench, with
//! what it assumes and leaves out, is in `bench/src/lib.rs`.

use cuprite_wire::spice::{analysis::Tran, measure::Signal};
use reflow_hot_plate_bench::{
    BENCH, Bench, Fault, PANEL, PLATE, Plate, Step, common::without_warnings, with_firmware,
};
use reflow_hot_plate_firmware::{Control, PROFILE, SENSOR_OPEN, State};

struct Run {
    steps: Vec<Step>,
    /// The temperature of the plate, in °C.
    plate: Signal,
}

fn simulate(bench: &Bench, seconds: f64) -> Run {
    let deck = bench.netlist().deck();
    let plate = deck.voltage("/PLATE").unwrap();
    let tran = Tran::new(10e-3, seconds).probe(&plate);
    let analysis = deck.analysis(&tran);

    let mut steps = vec![];
    let mut script = bench.script();
    let simulation = with_firmware(
        |step| steps.push(step),
        |models| analysis.run_with(models.with(PANEL, &mut script)),
    );
    let result = without_warnings(simulation.unwrap()).unwrap();
    let result = result.result(&tran).unwrap();
    Run {
        steps,
        plate: result.signal(&plate).unwrap(),
    }
}

impl Run {
    fn plate_at(&self, time: f64) -> f64 {
        self.plate.value_at(time).unwrap()
    }

    /// The first step in this state.
    fn first(&self, state: State) -> Option<Step> {
        self.steps.iter().find(|step| step.state == state).copied()
    }

    fn between(&self, from: f64, to: f64) -> impl Iterator<Item = &Step> {
        self.steps
            .iter()
            .filter(move |step| (from..to).contains(&step.time))
    }
}

/// The lowest and the highest value.
fn range(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::MAX, f64::MIN), |(low, high), value| {
        (low.min(value), high.max(value))
    })
}

/// Until here the profile rises or stays (237 °C at the end). From 10 s on, as the plate has to warm up its sensors first.
const RISE: (f64, f64) = (10.0, 200.0);

/// The error of what the firmware shows, and of the plate, while the profile rises.
fn errors(run: &Run) -> [(f64, f64); 2] {
    let rise = || run.between(RISE.0, RISE.1);
    let shown = range(rise().map(|step| step.shown - step.target));
    let plate = range(rise().map(|step| run.plate_at(step.time) - step.target));
    println!(
        "shown {:+.1} to {:+.1} °C, plate {:+.1} to {:+.1} °C",
        shown.0, shown.1, plate.0, plate.1
    );
    [shown, plate]
}

/// What the firmware shows stays within ±5 °C of the profile while this rises. The plate itself does not, as the PT100 of
/// this board is right and the firmware adds 5 °C to it. The way down is not controlled: the plate has no fan.
#[test]
fn profile() {
    let run = simulate(&BENCH, 361.0);
    for time in (0..=360).step_by(20).map(f64::from) {
        let step = run.between(time, time + 0.15).last().unwrap();
        println!(
            "{time:5.0} s: target {:3.0}, shown {:5.1}, plate {:5.1} °C, duty {:3.0} %",
            step.target,
            step.shown,
            run.plate_at(step.time),
            100.0 * step.duty,
        );
    }
    let [shown, plate] = errors(&run);
    assert!(shown.0 > -5.0 && shown.1 < 5.0, "{shown:?}");
    assert!(plate.0 < -5.0, "{plate:?}");

    let steps = || run.between(RISE.0, RISE.1);
    let count = steps().count() as f64;
    let average = steps()
        .map(|step| run.plate_at(step.time) - step.target)
        .sum::<f64>()
        / count;
    let share = |test: fn(f64) -> bool| {
        100.0 * steps().filter(|step| test(step.duty)).count() as f64 / count
    };
    let (off, full) = (share(|duty| duty == 0.0), share(|duty| duty == 1.0));
    println!("plate {average:+.1} °C on average; heater off {off:.0} %, full {full:.0} %");
    assert!((-5.0..0.0).contains(&average), "{average}");
    // The controller mostly switches between off and full.
    assert!(off + full > 50.0, "{off} {full}");

    let peak = run.plate.max();
    println!("peak {:.1} °C at {:.0} s", peak.value, peak.at);
    assert!((230.0..240.0).contains(&peak.value), "{peak:?}");

    // It is done after the 360 s of the profile, however hot the plate still is.
    assert!(run.first(State::Error).is_none());
    let done = run.first(State::Done).unwrap();
    let hot = run.plate_at(done.time);
    println!("done at {:.1} s with {hot:.0} °C", done.time);
    assert!((done.time - PROFILE.len() as f64).abs() < 0.5, "{done:?}");
    assert!(hot > 60.0, "{hot}");
}

/// The heater of 120 W is too weak for a plate with half more to heat than assumed.
#[test]
fn heavy_plate() {
    let plate = Plate {
        capacity: 60.0,
        ..PLATE
    };
    let run = simulate(&Bench { plate, ..BENCH }, RISE.1);
    let [shown, _] = errors(&run);
    assert!(shown.0 < -5.0, "{shown:?}");
    // Behind, although the heater is full on.
    let last = |step: &&Step| step.target - step.shown > 5.0 && step.time > 100.0;
    let duty = range(run.steps.iter().filter(last).map(|step| step.duty));
    assert_eq!(duty, (1.0, 1.0));
}

/// Sensors slower than assumed let the plate get hotter than the profile at the start.
#[test]
fn slow_sensors() {
    let plate = Plate { lag: 6.0, ..PLATE };
    let run = simulate(&Bench { plate, ..BENCH }, RISE.1);
    let [shown, plate] = errors(&run);
    assert!(shown.0 > -6.0 && shown.1 < 6.0, "{shown:?}");
    assert!(plate.1 > 10.0, "{plate:?}");
}

/// Until the firmware stops, and how. `None`: it does not.
fn stop(bench: &Bench, seconds: f64) -> (Run, Option<Step>) {
    let run = simulate(bench, seconds);
    let error = run.first(State::Error);
    match error {
        Some(step) => println!(
            "stops at {:.1} s: PT100 {:.1}, thermocouple {:.1}, plate {:.1} °C",
            step.time,
            step.rtd,
            step.thermocouple,
            run.plate_at(step.time)
        ),
        None => println!("does not stop"),
    }
    if let Some(step) = error {
        assert!(run.between(step.time, seconds).all(|s| s.duty == 0.0));
    }
    (run, error)
}

const FAULT_AT: f64 = 20.0;

fn with_fault(fault: Fault) -> Bench {
    Bench {
        fault,
        fault_at: FAULT_AT,
        ..BENCH
    }
}

/// More than 10 wrong readings in a row stop it, so a broken thermocouple does within 2 s.
#[test]
fn thermocouple_faults() {
    let (_, error) = stop(&with_fault(Fault::ThermocoupleOpen), 25.0);
    let after = error.unwrap().time - FAULT_AT;
    assert!(after > 1.0 && after < 2.0, "{after}");

    // It is noticed by the difference of the two sensors.
    let (run, error) = stop(&with_fault(Fault::ThermocoupleLoose), 45.0);
    let error = error.unwrap();
    assert!(error.time - FAULT_AT < 15.0, "{error:?}");
    assert!(error.rtd - error.thermocouple > 20.0);
    assert!(run.plate.final_value() < run.plate_at(error.time));
}

/// With wire 1 of the PT100 broken the firmware reads some 40 °C, and not an open sensor. It takes the thermocouple then,
/// as this is higher, and stops when the two are 20 °C apart.
#[test]
fn rtd_fault() {
    let early = Bench {
        fault_at: 8.0,
        ..with_fault(Fault::Rtd)
    };
    let (run, error) = stop(&early, 40.0);
    let error = error.unwrap();
    println!("{:.1} s after the break", error.time - early.fault_at);
    assert!((30.0..60.0).contains(&error.rtd), "{error:?}");
    assert!(error.thermocouple - error.rtd > 20.0);
    assert!(error.time - early.fault_at > 2.0);
    assert!(run.plate.max().value < 120.0);
}

/// The firmware has nothing but Q2 to switch the heater off. If it fails as a short circuit, the firmware notices that the
/// plate gets too hot, and can do nothing about it.
#[test]
fn shorted_mosfet() {
    let (run, error) = stop(&with_fault(Fault::MosfetShort), 250.0);
    let error = error.unwrap();
    assert!(error.shown > 270.0, "{error:?}");
    let end = run.plate.final_value();
    println!("{end:.0} °C at the end");
    assert!(end > run.plate_at(error.time) + 5.0);
}

/// Three resistors of the bridge at their limits of 1 %, each in the direction that makes the PT100 read more. The two
/// offsets of the firmware put it 10 °C over the thermocouple already, so 10 °C more stop a board without a fault.
#[test]
fn board_with_large_errors() {
    let bench = Bench {
        bridge: [990.0, 1010.0, 99.0],
        ..BENCH
    };
    let (_, error) = stop(&bench, 205.0);
    let error = error.unwrap();
    assert!(error.time > 100.0, "{error:?}");
    assert!(error.rtd - error.thermocouple > 20.0);
}

/// The limits of the firmware, without the circuit.
#[test]
fn limits_of_the_firmware() {
    let ticks_until_error = |thermocouple, rtd| {
        let mut control = Control::default();
        (1..=100).find(|_| {
            control.tick(thermocouple, rtd);
            control.state == State::Error
        })
    };
    // In hundredths of a degree.
    for (thermocouple, rtd) in [
        (2_000, 27_001),      // too different and too hot
        (26_000, 27_001),     // too hot
        (500, 999),           // too cold
        (2_500, 4_501),       // too different
        (SENSOR_OPEN, 1_500), // an open thermocouple
        (1_500, SENSOR_OPEN), // an open PT100
    ] {
        let ticks = ticks_until_error(thermocouple, rtd);
        assert_eq!(ticks, Some(11), "{thermocouple} {rtd}");
    }
    for (thermocouple, rtd) in [(26_000, 27_000), (500, 1_000), (2_500, 4_500)] {
        let ticks = ticks_until_error(thermocouple, rtd);
        assert_eq!(ticks, None, "{thermocouple} {rtd}");
    }

    // It does not start on a plate of 55 °C or more.
    let mut control = Control::default();
    control.tick(5_000, 5_500);
    assert_eq!(control.state, State::Precheck);
    control.tick(5_000, 5_499);
    assert_eq!(control.state, State::Heating);
}
