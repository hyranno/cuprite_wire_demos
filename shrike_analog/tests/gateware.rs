//! The whole board with the unmodified gateware of the original in the place of the FPGA: the feedback loops of the ADCs are closed, and the
//! values come out of the gateware as they do for the RP2040, over SPI. Compared with what the author predicts (`Bringup.md` and
//! `fpga/sim/run_sim.py` of the original), where the analog half is ideal but for the delay and the hysteresis of the comparator.
//!
//! Needs Verilator, and about ten minutes of one processor, so `cargo test` leaves these tests out: see `README.md`.

mod common;

use std::{path::PathBuf, sync::OnceLock, thread};

use common::{Bench, CLOCK, EDGE, PIN_OHMS, V3V3, assert_close, resistor, run, source, volts};
use cuprite_wire::{
    circuit::{Named, Node},
    naming::NetLabel,
    spice::{
        IndependentSource, Waveform,
        analysis::Tran,
        devices::Behavioral,
        digital::{
            DigitalDriver, DigitalSequence, InputCharacteristics, Level, OutputCharacteristics,
        },
        variation::Parameter,
        xspice::{DCosim, VerilatedModel, Verilator},
    },
};

/// The oscillator of the FPGA is not that of the RP2040. The test bench of the author makes it 200 ppm faster.
const FPGA_CLOCK: f64 = 19.996e-9;
/// From one SPI frame to the next one. Each has the values of both ADCs, and new codes for both DACs.
const FRAME: f64 = 20e-6;
/// When the first frame starts.
const START: f64 = 1e-6;
/// The first frames whose values are complete: each is made from the two windows before it.
const SKIP: usize = 3;
/// The firmware takes the mean of so many values.
const MEAN: usize = 5;
/// The delay of the comparator: typical, and five times that, as the author tries.
const TYPICAL: f64 = 47e-9;
const SLOW: f64 = 250e-9;
/// Two of the voltages that the author predicts a value for. The third one is the middle.
const LOW: f64 = 0.5;
const HIGH: f64 = 2.8;

fn gateware() -> &'static VerilatedModel {
    static MODEL: OnceLock<VerilatedModel> = OnceLock::new();
    MODEL.get_or_init(|| {
        let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("original/gateware");
        let files = [
            "main",
            "spi_mode0_slave",
            "dac_adc_registers",
            "sigma_delta_dac",
            "sigma_delta_adc",
        ];
        Verilator::new(files.map(|file| directory.join(file).with_extension("v")))
            .arg("--top-module")
            .arg("main")
            .cache_dir(concat!(env!("CARGO_TARGET_TMPDIR"), "/verilator"))
            .build()
            .unwrap_or_else(|error| panic!("{error}"))
    })
}

/// What the board and the FPGA are like. The default is the model of the author as far as this board allows it.
#[derive(Debug, Clone)]
struct Setup {
    /// At the inputs of the ADCs. Without them, the jumpers are closed and the DACs drive the ADCs.
    inputs: Option<[IndependentSource; 2]>,
    codes: [u32; 2],
    /// The resistance of the pins of the FPGA.
    pin_ohms: f64,
    /// How much longer the pulses of the FPGA are than its clocks.
    skew: f64,
    edge: f64,
    supply: IndependentSource,
    /// Parameters of parts, with their new values.
    changes: Vec<(&'static str, Parameter, f64)>,
    frames: usize,
}

impl Setup {
    fn new(inputs: [f64; 2], delay: f64) -> Self {
        let setup = Setup {
            inputs: Some(inputs.map(IndependentSource::voltage)),
            codes: [0x4000, 0xC000],
            pin_ohms: 0.1,
            skew: 0.0,
            edge: EDGE,
            supply: IndependentSource::voltage(V3V3),
            changes: vec![],
            frames: SKIP + MEAN,
        };
        setup.with("/comparators", "tpd", delay)
    }

    /// The output of a DAC. Every pulse is longer by `skew`, and there are as many as there are ones or zeros, whichever are fewer.
    fn dac(&self, channel: usize) -> f64 {
        let code = self.codes[channel];
        let pulses = f64::from(code.min(0x1_0000 - code)) / 65536.0 / FPGA_CLOCK;
        volts(code) + V3V3 * pulses * self.skew
    }

    fn with(mut self, part: &'static str, name: &str, value: f64) -> Self {
        self.changes
            .push((part, Parameter::Named(name.into()), value));
        self
    }

    fn with_value(mut self, part: &'static str, value: f64) -> Self {
        self.changes.push((part, Parameter::Value, value));
        self
    }
}

#[derive(Debug)]
struct Measured {
    /// What the RP2040 calculates from each frame, in volts, from the first complete one on.
    values: [Vec<f64>; 2],
    /// Peak to peak, at the integrator.
    ripple: [f64; 2],
    /// At the input.
    input: [f64; 2],
}

impl Measured {
    fn mean(&self, channel: usize) -> f64 {
        let values = &self.values[channel];
        values[values.len() - MEAN..].iter().sum::<f64>() / MEAN as f64
    }
}

/// The SPI of the RP2040, as `pio_spi_frame.pio` of the original makes it and `tb_analog.v` repeats it: 64 bits at 5 MHz.
struct Spi {
    select: DigitalSequence,
    clock: DigitalSequence,
    data: DigitalSequence,
    /// When the RP2040 reads the bits of each frame.
    samples: Vec<Vec<f64>>,
}

impl Spi {
    fn new(frames: usize, codes: [u32; 2]) -> Self {
        let mut spi = Spi {
            select: DigitalSequence::new(Level::High),
            clock: DigitalSequence::new(Level::Low),
            data: DigitalSequence::new(Level::Low),
            samples: vec![],
        };
        let word = 0xA5 << 56 | u64::from(codes[0]) << 32 | u64::from(codes[1]) << 16;
        for frame in 0..frames {
            let mut time = START + frame as f64 * FRAME;
            spi.select.push(time, Level::Low);
            time += 2.0 * CLOCK;
            let mut samples = vec![];
            for bit in 0..64 {
                if bit % 32 == 0 {
                    time += CLOCK;
                }
                let level = Level::from(word >> (63 - bit) & 1 == 1);
                spi.data.push(time, level);
                spi.clock.push(time + 5.0 * CLOCK, Level::High);
                samples.push(time + 8.0 * CLOCK);
                time += 10.0 * CLOCK;
                spi.clock.push(time, Level::Low);
                if bit % 32 == 31 {
                    time += CLOCK;
                }
            }
            spi.select.push(time, Level::High);
            spi.samples.push(samples);
        }
        spi
    }
}

/// The voltage for the weighted count of a frame, from the lengths of its two windows, as the firmware calculates it.
fn decode(first: u64, second: u64, count: u64) -> f64 {
    let weights = (first * (first + 1) / 2 + second * (second + 1) / 2) as f64;
    (weights - count as f64) / weights * V3V3
}

/// The gateware at the nets of the board. Its pins have the levels of the supply of the module.
fn add_gateware(bench: &mut Bench, setup: &Setup, spi: &Spi) -> Node {
    let (v3, gnd) = (bench.ports.module.v3, bench.ports.module.gnd);
    // 2.0 V and 0.35 times the supply, from the datasheet of the FPGA. The bench has the capacitance of the pins.
    let mut input = InputCharacteristics::cmos(V3V3).with_capacitance(0.0);
    (input.threshold_low, input.threshold_high) = (0.35 * V3V3, 2.0);
    // An edge counts half of its time, so this makes each pulse longer by `skew`.
    let logic = OutputCharacteristics::cmos(1.0)
        .with_resistance(1.0)
        .with_edges(setup.edge, setup.edge + 2.0 * setup.skew);
    let c = &mut bench.c;
    let fpga = c.instantiate_part(Named("fpga", gateware().part(&input, &logic)));
    c.connect(fpga[DCosim::GND], gnd);

    let half = FPGA_CLOCK / 2.0;
    let clock = IndependentSource::voltage(0.0).with_waveform(Waveform::Pulse {
        initial: 0.0,
        pulsed: V3V3,
        delay: half,
        rise: EDGE,
        fall: EDGE,
        width: half - EDGE,
        period: FPGA_CLOCK,
    });
    source(c, "fpga_clock", clock, fpga["clk"], gnd);
    let reset = DigitalSequence::new(Level::Low).at(200e-9, Level::High);
    for (pin, sequence) in [
        ("rst_n", &reset),
        ("spi_ss_n", &spi.select),
        ("spi_sck", &spi.clock),
        ("spi_mosi", &spi.data),
    ] {
        let driver = DigitalDriver::new(OutputCharacteristics::cmos(V3V3), sequence.clone());
        let driver = c.instantiate_part(Named(pin, driver));
        c.connect(driver.out, fpga[pin]);
        c.connect(driver.gnd, gnd);
    }

    let (adcs, dacs) = (&bench.ports.adcs, &bench.ports.dacs);
    for (i, (adc, dac)) in adcs.iter().zip(dacs).enumerate() {
        c.connect(fpga[format!("adc{i}_cmp").as_str()], adc.signals.comparator);
        for (name, node) in [
            (format!("adc{i}_feedback"), adc.signals.feedback),
            (format!("dac{i}_out"), dac.pulses),
        ] {
            let pin = Behavioral::new(
                ["logic", "out", "v3", "gnd"],
                [
                    "B1 drive gnd V = V(logic, gnd) * V(v3, gnd)".to_string(),
                    format!("R1 drive out {}", setup.pin_ohms),
                ],
            );
            let pin = c.instantiate_part(Named(&format!("pin_{name}"), pin));
            for (from, to) in [
                ("logic", fpga[name.as_str()]),
                ("out", node),
                ("v3", v3),
                ("gnd", gnd),
            ] {
                c.connect(pin[from], to);
            }
        }
    }
    // These go nowhere in this test: the enables of the outputs, which are always on but for that of the SPI.
    for name in [
        "clk_en",
        "spi_miso_en",
        "dac0_out_en",
        "dac1_out_en",
        "adc0_feedback_en",
        "adc1_feedback_en",
    ] {
        resistor(c, &format!("load_{name}"), 1e6, fpga[name], gnd);
    }
    fpga["spi_miso"]
}

fn measure(setup: &Setup) -> Measured {
    let mut bench = Bench::with_supply(setup.supply.clone());
    for i in 0..2 {
        let input = bench.ports.adcs[i].input;
        match &setup.inputs {
            Some(inputs) => bench.drive(&format!("input{i}"), inputs[i].clone(), input),
            None => {
                let output = bench.ports.dacs[i].output;
                resistor(&mut bench.c, &format!("jumper{i}"), 1e-3, output, input);
            }
        }
    }
    let spi = Spi::new(setup.frames, setup.codes);
    let miso = add_gateware(&mut bench, setup, &spi);
    let gnd = bench.ports.module.gnd;
    resistor(&mut bench.c, "load_miso", 1e6, miso, gnd);
    bench.c.label(miso, NetLabel::global("MISO"));

    let mut netlist = bench.into_spice();
    for (part, parameter, value) in &setup.changes {
        netlist = netlist
            .with_changed(*part, parameter.clone(), *value)
            .unwrap();
    }
    let mut deck = netlist.deck();
    for i in 0..2 {
        deck = deck
            .initial_condition(format!("/adc{i}/VINT").as_str(), V3V3 / 2.0)
            .unwrap();
        // The DACs start when the first frame has ended, and the gateware has seen it. Until then the capacitor loses a little.
        let wait = START + 651.0 * CLOCK;
        let start = setup.dac(i) * (wait / 100e-6).exp();
        deck = deck
            .initial_condition(format!("/dac{i}/FILTERED").as_str(), start)
            .unwrap();
    }
    let miso = deck.voltage("MISO").unwrap();
    let integrators = [0, 1].map(|i| deck.voltage(format!("/adc{i}/VINT").as_str()).unwrap());
    let inputs = [0, 1].map(|i| deck.voltage(format!("/ADC{i}_IN").as_str()).unwrap());
    let end = START + setup.frames as f64 * FRAME;
    let tran = Tran::new(CLOCK / 2.0, end)
        .with_max_step(CLOCK / 2.0)
        .probe(&miso)
        .probes(integrators.iter().chain(&inputs).cloned());
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();

    let signal = result.signal(&miso).unwrap();
    let mut values = [vec![], vec![]];
    let mut previous = 0;
    for (number, samples) in spi.samples.iter().enumerate() {
        let bits = samples.iter().fold(0u64, |word, time| {
            word << 1 | u64::from(signal.value_at(*time).unwrap() > 0.5)
        });
        // As `frame_tx` of `main.v` has it.
        let length = bits >> 48 & 0xFFF;
        if number >= SKIP {
            assert!((995..=1005).contains(&length), "window of {length}");
            for (values, count) in values.iter_mut().zip([bits >> 24, bits]) {
                values.push(decode(previous, length, count & 0x3F_FFFF));
            }
        }
        previous = length;
    }
    let steady = end - MEAN as f64 * FRAME..end;
    Measured {
        values,
        ripple: integrators.map(|probe| {
            let signal = result.signal(&probe).unwrap();
            signal.window(steady.clone()).unwrap().peak_to_peak()
        }),
        input: inputs.map(|probe| {
            let signal = result.signal(&probe).unwrap();
            signal.window(steady.clone()).unwrap().average()
        }),
    }
}

/// Several at the same time: each takes ngspice about ten seconds.
fn measure_all<const N: usize>(setups: [Setup; N]) -> [Measured; N] {
    thread::scope(|scope| {
        let runs = setups.map(|setup| scope.spawn(move || measure(&setup)));
        runs.map(|run| run.join().unwrap())
    })
}

/// The errors at 0.5 V, 1.65 V and 2.8 V of what `setup` makes for two inputs, in volts.
fn errors(setup: impl Fn([f64; 2]) -> Setup) -> [f64; 3] {
    let [ends, middle] = measure_all([setup([LOW, HIGH]), setup([V3V3 / 2.0; 2])]);
    [
        ends.mean(0) - LOW,
        middle.mean(0) - V3V3 / 2.0,
        ends.mean(1) - HIGH,
    ]
}

#[track_caller]
fn check(what: &str, errors: [f64; 3], expected: [f64; 3], tolerance: f64) {
    let [low, middle, high] = errors.map(|error| error * 1e3);
    println!("{what}: {low:+.1} mV, {middle:+.1} mV, {high:+.1} mV");
    for (error, expected) in errors.into_iter().zip(expected) {
        assert_close(what, error * 1e3, expected, tolerance);
    }
}

/// The table of `Bringup.md`: 5 mV and 15 mV towards the middle at 0.5 V and 2.8 V, and a ripple of 8.5 mVpp and 23 mVpp.
#[test]
#[ignore = "needs Verilator"]
fn the_author_predicted_these_values() {
    for (delay, error, ripple) in [(TYPICAL, 5.0, 8.5), (SLOW, 15.0, 23.0)] {
        let setup = |inputs| Setup::new(inputs, delay);
        let what = format!("{:.0} ns", delay * 1e9);
        check(&what, errors(setup), [error, 0.0, -error], 1.0);
        let measured = measure(&setup([V3V3 / 2.0, 0.05]));
        println!(
            "{what}: ripple {:.1} mVpp, and {:+.1} mV at 0.05 V",
            measured.ripple[0] * 1e3,
            (measured.mean(1) - 0.05) * 1e3
        );
        assert_close("ripple", measured.ripple[0] * 1e3, ripple, 1.0);
        // The limit in `run_sim.py` near the ends of the range.
        assert!((measured.mean(1) - 0.05).abs() < 40e-3);
    }
}

/// What the prediction leaves out, each alone, with the typical delay.
#[test]
#[ignore = "needs Verilator"]
fn what_else_moves_the_values() {
    let base = |inputs| Setup::new(inputs, TYPICAL);
    let pins = |inputs| Setup {
        pin_ohms: PIN_OHMS,
        ..base(inputs)
    };
    let skew = |inputs| Setup {
        skew: 0.5e-9,
        ..base(inputs)
    };
    let edges = |inputs| Setup {
        edge: 1e-9,
        ..base(inputs)
    };
    let supply = |inputs| Setup {
        supply: IndependentSource::voltage(3.2),
        ..base(inputs)
    };
    let comparator = |inputs| base(inputs).with("/comparators", "vos", 5e-3);
    let amplifier = |inputs| base(inputs).with("/amplifiers", "vos", 4.5e-3);
    let input = |inputs| {
        let setup = base(inputs).with_value("/adc0/r_input", 47e3 * 1.001);
        setup.with_value("/adc1/r_input", 47e3 * 1.001)
    };
    let divider = |inputs| base(inputs).with_value("/supply/r_ref_top", 10e3 * 1.001);
    // By hand, in millivolts: the input moves by twice the offset of the comparator, as it has half of the weight at the integrator. The
    // error of a resistor acts on the distance from the middle, and that of the supply on the value itself (and a little on the
    // error that is there without it). The pins add their 40 ohm to the
    // resistor of the feedback. The effect of longer pulses is that of one pulse in each period of the loop, of about 440 ns in the middle.
    type Variant<'a> = (&'a str, &'a (dyn Fn([f64; 2]) -> Setup + Sync), [f64; 3]);
    let variants: [Variant; 8] = [
        ("edges of 1 ns", &edges, [0.0; 3]),
        ("pins of 40 ohm", &pins, [-1.0, 0.0, 1.0]),
        ("pulses 0.5 ns longer", &skew, [1.9, 3.8, 1.9]),
        ("comparator offset 5 mV", &comparator, [-10.0; 3]),
        ("amplifier offset 4.5 mV", &amplifier, [4.5; 3]),
        ("input resistor +0.1 %", &input, [1.15, 0.0, -1.15]),
        (
            "upper resistor of the reference +0.1 %",
            &divider,
            [1.65; 3],
        ),
        ("supply 3.2 V", &supply, [15.5, 51.6, 87.1]),
    ];
    let (nothing, results) = thread::scope(|scope| {
        let nothing = scope.spawn(|| errors(base));
        let runs = variants.map(|(_, setup, _)| scope.spawn(move || errors(setup)));
        (nothing.join().unwrap(), runs.map(|run| run.join().unwrap()))
    });
    for ((what, _, shifts), errors) in variants.into_iter().zip(results) {
        let expected = [0, 1, 2].map(|i| nothing[i] * 1e3 + shifts[i]);
        check(what, errors, expected, 0.5);
    }
}

/// The two ADCs share the reference, the supply and the chips.
#[test]
#[ignore = "needs Verilator"]
fn one_channel_does_not_move_the_other() {
    let setup = |other| Setup::new([1.0, other], TYPICAL);
    let results = measure_all([0.5, 1.0, 2.8].map(setup));
    let values = results.map(|measured| measured.mean(0));
    println!("1 V, with 0.5 V, 1 V and 2.8 V at the other input: {values:.5?}");
    for value in values {
        assert_close("with another input", value, values[0], 0.1e-3);
    }
}

/// As in the check of the author after the assembly: the jumpers JP1 and JP2 are closed, and the ADCs read what the DACs make from the
/// codes in the SPI frames. The author allows 0.1 V.
#[test]
#[ignore = "needs Verilator"]
fn the_adcs_read_the_dacs() {
    let code = |volts: f64| (volts / V3V3 * 65536.0).round() as u32;
    // The ADC adds its own error of the test before this one to that of the DAC.
    for (skew, dac, adc) in [
        (0.0, [0.0, 0.0, 0.0], [4.1, 0.0, -3.7]),
        (0.5e-9, [13.0, 43.4, 13.0], [19.1, 47.0, 11.2]),
    ] {
        let setup = |wanted: [f64; 2]| Setup {
            inputs: None,
            codes: wanted.map(code),
            pin_ohms: PIN_OHMS,
            skew,
            // The input filters start at the voltage from before the DACs run.
            frames: 14,
            ..Setup::new(wanted, TYPICAL)
        };
        let [ends, middle] = measure_all([setup([LOW, HIGH]), setup([V3V3 / 2.0; 2])]);
        let what = |chip| format!("{chip}, pulses {:.1} ns longer", skew * 1e9);
        let errors = |of: &dyn Fn(&Measured, usize) -> f64| {
            [
                of(&ends, 0) - LOW,
                of(&middle, 0) - V3V3 / 2.0,
                of(&ends, 1) - HIGH,
            ]
        };
        check(&what("DAC"), errors(&|run, i| run.input[i]), dac, 0.5);
        check(&what("ADC"), errors(&Measured::mean), adc, 0.7);
    }
}

/// A calibration at 0.5 V and 2.8 V, of a board where much is at its limit. That of the author has two points too.
#[test]
#[ignore = "needs Verilator"]
fn calibration() {
    for skew in [0.0, 0.5e-9] {
        let setup = |inputs| {
            let setup = Setup {
                pin_ohms: PIN_OHMS,
                skew,
                supply: IndependentSource::voltage(3.2),
                ..Setup::new(inputs, SLOW)
            };
            let setup = setup.with("/comparators", "vos", 5e-3);
            let setup = setup.with("/amplifiers", "vos", 4.5e-3);
            setup.with_value("/supply/r_ref_top", 10e3 * 1.001)
        };
        let inputs = [[LOW, HIGH], [1.0, 2.3], [1.65, 1.65]];
        let results = measure_all(inputs.map(setup));
        let (low, high) = (results[0].mean(0), results[0].mean(1));
        let gain = (HIGH - LOW) / (high - low);
        for (inputs, measured) in inputs.iter().zip(&results) {
            for (channel, input) in inputs.iter().enumerate() {
                let raw = measured.mean(channel);
                let calibrated = LOW + (raw - low) * gain - input;
                println!(
                    "pulses {:.1} ns longer, {input} V: {:+.1} mV, calibrated {:+.2} mV",
                    skew * 1e9,
                    (raw - input) * 1e3,
                    calibrated * 1e3
                );
                assert!(raw - input > 20e-3);
                assert_close("calibrated", calibrated, 0.0, 1e-3);
            }
        }
    }
}
