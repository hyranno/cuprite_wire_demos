//! The soil moisture: the capacitance of the electrode in the soil, and what the ADC reads.
//!
//! Assumed: the electrode is a capacitor to GND. Its capacitance is in no drawing, so it comes from the calibration of the author at 3.0 V,
//! and the other voltages are what is compared.

mod common;

use b_parasite::soil::SoilSensor;
use common::{
    Error, PIN_OHMS, PIN_OHMS_RANGE, assert_close, capacitor, ground, resistor, run, solve, source,
    to_spice,
};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    spice::{
        IndependentSource, Waveform,
        analysis::{Op, Tran},
        measure::Signal,
        run_cases, run_cases_named,
        variation::Parameter,
    },
};

/// The firmware (`prstlib`, the overlay for 2.0.0): what the ADC reads in the air and in water, by the voltage of the cell.
fn dry(volts: f64) -> f64 {
    334.0 + 110.0 * volts - 15.3 * volts * volts
}

fn wet(volts: f64) -> f64 {
    299.0 - 83.1 * volts + 11.2 * volts * volts
}

/// Where the author measured for the calibration: "from around 3.0 V down to 2.0 V" (issue #79 of the original).
const VOLTAGES: [f64; 5] = [2.8, 2.6, 2.4, 2.2, 2.0];

/// The moisture that the firmware shows with 0 %, 10 %, 25 %, 50 %, 75 % and 100 % of the capacitance that water adds.
const PERCENT: [f64; 6] = [0.0, 33.0, 63.0, 85.0, 95.0, 100.0];

#[derive(Clone, Copy)]
struct Bench {
    volts: f64,
    farads: f64,
    /// Of the pin that sends the PWM.
    pin: f64,
    /// In series with the capacitance of the electrode: the water, or the soil.
    series: f64,
    /// The transistor that empties the electrode works.
    discharge: bool,
}

impl Default for Bench {
    fn default() -> Self {
        Bench {
            volts: 3.0,
            farads: 30e-12,
            pin: PIN_OHMS,
            series: 1e-3,
            discharge: true,
        }
    }
}

struct Measured {
    /// Of the ADC: 10 bits, and its full scale is 1.5 times the voltage of the cell.
    reading: f64,
    /// Lowest and highest voltage of the electrode.
    electrode: [f64; 2],
    /// Average current from the cell, into the PWM.
    current: f64,
}

impl Bench {
    /// The sensor, with the electrode in the soil and a source behind the pin.
    fn circuit(&self, pwm: IndependentSource) -> (CircuitBuilder, Node, Node) {
        let mut c = CircuitBuilder::new();
        let soil = c.instantiate_subcircuit(Named("soil", SoilSensor));
        let gnd = soil.gnd;
        ground(&mut c, gnd);
        let water = c.add_node();
        resistor(&mut c, "water", self.series, soil.electrode, water);
        capacitor(&mut c, "electrode", self.farads, water, gnd);
        let pin = c.add_node();
        source(&mut c, "pwm", pwm, pin, gnd);
        resistor(&mut c, "pin", self.pin, pin, soil.signals.pwm);
        (c, soil.signals.level, soil.electrode)
    }

    /// 500 kHz, high for 1 µs. After 5 ms, five time constants of the output, nothing changes any more; the firmware waits for 30 ms.
    fn measure(&self) -> Measured {
        const END: f64 = 5e-3;
        let pwm = Waveform::Pulse {
            initial: 0.0,
            pulsed: self.volts,
            delay: 0.0,
            rise: 10e-9,
            fall: 10e-9,
            width: 0.99e-6,
            period: 2e-6,
        };
        let pwm = IndependentSource::voltage(0.0).with_waveform(pwm);
        let (c, level, electrode) = self.circuit(pwm);
        let mut netlist = to_spice(c);
        if !self.discharge {
            let saturation = Parameter::Named("is".into());
            netlist = netlist
                .with_changed("/soil/discharge", saturation, 1e-30)
                .unwrap();
        }
        let deck = netlist.deck();
        let level = deck.voltage(level).unwrap();
        let electrode = deck.voltage(electrode).unwrap();
        let current = deck.current("/pwm").unwrap();
        let probes = [level.clone(), electrode.clone(), current.clone()];
        let tran = Tran::new(50e-9, END).with_max_step(40e-9).probes(probes);
        let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
        let end = |probe| {
            let signal = result.signal(probe).unwrap();
            signal.window(END - 20e-6..END).unwrap()
        };
        let electrode = end(&electrode);
        // What flows back into the pin while it is low goes to GND, not into the cell.
        let current = end(&current);
        let from_cell = current.values().iter().map(|i| (-i).max(0.0)).collect();
        let from_cell = Signal::new(current.scale().to_vec(), from_cell).unwrap();
        Measured {
            reading: end(&level).average() / (1.5 * self.volts) * 1024.0,
            electrode: [electrode.min().value, electrode.max().value],
            current: from_cell.average(),
        }
    }

    /// The capacitance with this reading at 3.0 V.
    fn fit(self, reading: f64) -> f64 {
        solve(reading, 5e-12, 2e-9, |farads| {
            Bench { farads, ..self }.measure().reading
        })
    }
}

/// The capacitances that explain the calibration at 3.0 V, and then the readings at the other voltages, which nothing was fitted to. For the
/// typical pin and the limits of its resistance, and with the resistance of water in series.
#[test]
fn calibration() {
    let [low, high] = PIN_OHMS_RANGE;
    let typical = Bench::default();
    let benches = [
        typical,
        Bench {
            pin: low,
            ..typical
        },
        Bench {
            pin: high,
            ..typical
        },
        Bench {
            series: 200.0,
            ..typical
        },
    ];
    let cases: Vec<_> = benches
        .into_iter()
        .flat_map(|bench| {
            [
                (bench, "air", dry as fn(f64) -> f64, 25e-12..32e-12),
                (bench, "water", wet, 440e-12..560e-12),
            ]
        })
        .collect();
    let name = |(bench, medium, ..): &(Bench, _, _, _)| {
        format!(
            "{medium}, pin {} Ω, {} Ω in series",
            bench.pin, bench.series
        )
    };
    let results = run_cases_named(&cases, name, |(bench, _, formula, _)| {
        let farads = bench.fit(formula(3.0));
        let readings = VOLTAGES.map(|volts| {
            let bench = Bench {
                volts,
                farads,
                ..*bench
            };
            bench.measure().reading
        });
        Ok::<_, Error>((farads, readings))
    })
    .unwrap();
    for ((bench, medium, formula, expected), (farads, readings)) in cases.iter().zip(results) {
        println!(
            "{medium}, pin {} Ω, {} Ω in series: {:.1} pF",
            bench.pin,
            bench.series,
            farads * 1e12
        );
        assert!(expected.contains(&farads), "{farads}");
        for (volts, reading) in VOLTAGES.into_iter().zip(readings) {
            println!("  {volts} V: {reading:.1}, author {:.1}", formula(volts));
            assert_close("reading", reading, formula(volts), 6.0);
        }
    }
}

/// The firmware takes the reading as linear between air and water. The capacitance is not: half of it already shows most of the moisture.
#[test]
fn moisture_is_not_linear() {
    const AIR: f64 = 28.5e-12;
    const WATER: f64 = 466e-12;
    let parts = [0.0, 0.1, 0.25, 0.5, 0.75, 1.0];
    let percent = run_cases(&parts, |part| {
        let farads = AIR + part * (WATER - AIR);
        let bench = Bench {
            farads,
            ..Bench::default()
        };
        Ok::<_, Error>(100.0 * (bench.measure().reading - dry(3.0)) / (wet(3.0) - dry(3.0)))
    })
    .unwrap();
    for (part, percent) in parts.iter().zip(&percent) {
        println!("{:3.0} % of the capacitance: {percent:.0} %", part * 100.0);
    }
    for (percent, expected) in percent.into_iter().zip(PERCENT) {
        assert_close("moisture", percent, expected, 2.0);
    }
}

/// What the transistor is for: without it, the electrode in water does not get empty while the PWM is low. Then the reading is higher, and
/// half of the range is lost.
#[test]
fn discharge() {
    let benches = [
        (28.5e-12, true),
        (28.5e-12, false),
        (466e-12, true),
        (466e-12, false),
    ];
    let results = run_cases(&benches, |&(farads, discharge)| {
        let bench = Bench {
            farads,
            discharge,
            ..Bench::default()
        };
        Ok::<_, Error>(bench.measure())
    })
    .unwrap();
    for ((farads, discharge), measured) in benches.iter().zip(&results) {
        let Measured {
            reading,
            electrode: [low, high],
            current,
        } = measured;
        println!(
            "{:.0} pF, transistor {discharge}: {reading:.0}, electrode {low:.2} V to {high:.2} V, {:.0} µA",
            farads * 1e12,
            current * 1e6
        );
    }
    let range = |air: usize, water: usize| results[air].reading - results[water].reading;
    assert_close("range", range(0, 2), 375.0, 10.0);
    assert_close("range without it", range(1, 3), 235.0, 15.0);
    // It conducts only until its base-emitter voltage is left.
    assert_close("rest in water", results[2].electrode[0], 0.55, 0.05);
    // From the cell, for 30 ms in ten minutes.
    assert_close("current in air", results[0].current, 50e-6, 5e-6);
    assert_close("current in water", results[2].current, 120e-6, 10e-6);
}

/// Between two measurements the pin is low, and the sensor takes nothing. If it were high, the resistor of the peak detector would take nearly as
/// much as the whole board does in its sleep (3.09 µA, measured by the author).
#[test]
fn between_measurements() {
    let current = |volts| {
        let (c, _, _) = Bench::default().circuit(IndependentSource::voltage(volts));
        let deck = to_spice(c).deck();
        let current = deck.current("/pwm").unwrap();
        let op = Op::new().probe(&current);
        let result = run(deck.analysis(&op)).unwrap().result(&op).unwrap();
        -result.get(&current).unwrap()
    };
    let [low, high] = [0.0, 3.0].map(current);
    println!("low {low:.1e} A, high {:.2} µA", high * 1e6);
    assert_close("low", low, 0.0, 1e-9);
    assert_close("high", high, 2.64e-6, 0.1e-6);
}
