//! The DACs, with the pulses that the gateware makes for a code, compared with what the author calculated (`tools/dac_sim.py` of the
//! original, where the pin of the FPGA and the buffer are ideal).

mod common;

use common::{Bench, CLOCK, V3V3, assert_close, change, pulses, resistor, run, run_ac, volts};
use cuprite_wire::spice::{
    IndependentSource, SpiceDeck, Waveform,
    analysis::{Ac, Op, Probe, Tran},
};

/// 10 kΩ and 10 nF.
const TAU: f64 = 100e-6;

/// The board with a source for each DAC.
fn dacs(sources: [IndependentSource; 2]) -> Bench {
    let mut bench = Bench::new();
    bench.idle_adcs();
    for (i, source) in sources.into_iter().enumerate() {
        let node = bench.ports.dacs[i].pulses;
        bench.pin(&format!("dac{i}"), source, node);
    }
    bench
}

fn outputs(deck: &SpiceDeck) -> [Probe; 2] {
    ["/DAC0_OUT", "/DAC1_OUT"].map(|net| deck.voltage(net).unwrap())
}

#[derive(Debug)]
struct Pulsed {
    /// At the output.
    mean: f64,
    /// At the output, and before the buffer.
    ripple: f64,
    filter_ripple: f64,
}

/// What the DACs do in the last `window` seconds, from a start at `expected`.
fn pulsed(codes: [u32; 2], skew: f64, expected: [f64; 2], stop: f64, window: f64) -> [Pulsed; 2] {
    let sources =
        codes.map(|code| IndependentSource::voltage(0.0).with_waveform(pulses(code, skew)));
    let mut deck = dacs(sources).into_spice().deck();
    let nets = ["/dac0/FILTERED", "/dac1/FILTERED"];
    for (net, volts) in nets.into_iter().zip(expected) {
        deck = deck.initial_condition(net, volts).unwrap();
    }
    let filters = nets.map(|net| deck.voltage(net).unwrap());
    let outputs = outputs(&deck);
    // With longer steps, ngspice jumps over some of the pulses.
    let tran = Tran::new(CLOCK, stop)
        .with_max_step(CLOCK / 2.0)
        .probes(filters.iter().chain(&outputs).cloned());
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    [0, 1].map(|i| {
        let [filter, output] = [&filters[i], &outputs[i]].map(|probe| {
            let signal = result.signal(probe).unwrap();
            signal.window(stop - window..stop).unwrap()
        });
        Pulsed {
            mean: output.average(),
            ripple: output.peak_to_peak(),
            filter_ripple: filter.peak_to_peak(),
        }
    })
}

/// The ripple as the author calculates it, with the filter solved for each clock.
fn author(code: u32) -> f64 {
    let decay = (-CLOCK / TAU).exp();
    let (mut sum, mut level) = (0, volts(code));
    let (mut low, mut high) = (f64::MAX, f64::MIN);
    for clock in 0..3 * 65536 {
        sum += code;
        let pin = if sum > 0xFFFF { V3V3 } else { 0.0 };
        sum &= 0xFFFF;
        level = pin + (level - pin) * decay;
        if clock >= 65536 {
            low = low.min(level);
            high = high.max(level);
        }
    }
    high - low
}

/// The filter has the ripple that the author calculated, and the buffer, which is too slow for most of it, makes it smaller.
#[test]
fn ripple_is_at_most_that_of_the_author() {
    // Both codes of a pair have the same period, but for the first one.
    for (codes, stop) in [
        ([0x8000, 0x4000], TAU),
        ([0x1000, 0xF000], TAU),
        ([0x0100, 0xFF00], 2.0 * TAU),
    ] {
        let rest = codes[1].min(0x1_0000 - codes[1]);
        let period = f64::from(0x1_0000 / rest) * CLOCK;
        let results = pulsed(codes, 0.0, codes.map(volts), stop, period);
        for (code, result) in codes.into_iter().zip(results) {
            let error = result.mean - volts(code);
            println!(
                "{code:#06x}: {:+.3} mV, ripple {:.3} mVpp, before the buffer {:.3} mVpp, author {:.3} mVpp",
                error * 1e3,
                result.ripple * 1e3,
                result.filter_ripple * 1e3,
                author(code) * 1e3,
            );
            assert_close("mean", error, 0.0, 0.15e-3);
            assert_close("ripple", result.filter_ripple, author(code), 0.01e-3);
            assert!(result.ripple < author(code));
        }
    }
}

/// What the author's model leaves out: if the falling edges of the pin come later than the rising ones, each pulse is longer. In
/// the middle of the range half of all clocks have a pulse, at the ends none, so this is not a straight line and a calibration at two points
/// does not remove it. The datasheet of the FPGA does not give this difference.
#[test]
fn edges_with_different_delays_bend_the_curve() {
    const SKEW: f64 = 0.5e-9;
    for (codes, by_hand) in [
        ([0x8000, 0x4000], [41.25e-3, 20.63e-3]),
        ([0x2000, 0xF000], [10.31e-3, 5.16e-3]),
    ] {
        let mut expected = codes.map(volts);
        for (volts, error) in expected.iter_mut().zip(by_hand) {
            *volts += error;
        }
        let results = pulsed(codes, SKEW, expected, 2.0 * TAU, 16.0 * CLOCK);
        for ((code, result), by_hand) in codes.into_iter().zip(results).zip(by_hand) {
            let error = result.mean - volts(code);
            println!("{code:#06x}: {:+.1} mV with 0.5 ns", error * 1e3);
            assert_close("error", error, by_hand, 0.3e-3);
        }
    }
}

/// The lowest and the highest output: a typical amplifier, and the 25 mV that its datasheet promises.
#[test]
fn ends_of_the_range() {
    for (swing, expected) in [(0.5e-3, 0.5e-3), (25e-3, 25e-3)] {
        let netlist = dacs([0.0, V3V3].map(IndependentSource::voltage)).into_spice();
        let deck = change(netlist, ["/amplifiers"], "swing", swing).deck();
        let outputs = outputs(&deck);
        let op = Op::new().probes(outputs.iter().cloned());
        let result = run(deck.analysis(&op)).unwrap().result(&op).unwrap();
        let [low, high] = outputs.map(|output| result.get(&output).unwrap());
        println!(
            "{:.1} mV, and {:.1} mV below the supply",
            low * 1e3,
            (V3V3 - high) * 1e3
        );
        assert_close("low", low, expected, 2e-3);
        assert_close("high", V3V3 - high, expected, 2e-3);
    }
}

/// From code 0x1000 to 0xF000 and back, with the mean of the pulses.
#[test]
fn settling() {
    const START: f64 = 10e-6;
    let (low, high) = (volts(0x1000), volts(0xF000));
    let step = |from, to| {
        let edge = Waveform::Pwl(vec![(0.0, from), (START, from), (START + 1e-9, to)]);
        IndependentSource::voltage(0.0).with_waveform(edge)
    };
    let deck = dacs([step(low, high), step(high, low)]).into_spice().deck();
    let outputs = outputs(&deck);
    let tran = Tran::new(1e-6, 1.5e-3)
        .with_max_step(1e-6)
        .probes(outputs.iter().cloned());
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    for (output, end) in outputs.iter().zip([high, low]) {
        let points = result.scale().iter().zip(result.get(output).unwrap());
        // 1 % of the step, and one step of 12 bits.
        for (tolerance, expected) in [(0.01 * (high - low), 4.6), (V3V3 / 4096.0, 8.2)] {
            let mut outside = points.clone().filter(|(_, v)| (*v - end).abs() > tolerance);
            let time = outside.next_back().unwrap().0 - START;
            println!(
                "within {:.1} mV after {:.0} µs",
                tolerance * 1e3,
                time * 1e6
            );
            assert_close("settling", time / TAU, expected, 0.1);
        }
    }
}

/// 1.6 kHz, and what 100 Ω cost with a load.
#[test]
fn bandwidth_and_load() {
    let middle = IndependentSource::voltage(V3V3 / 2.0);
    let mut bench = dacs([middle.clone().with_ac(1.0), middle]);
    let (loaded, gnd) = (bench.ports.dacs[1].output, bench.ports.module.gnd);
    resistor(&mut bench.c, "load", 10e3, loaded, gnd);
    let deck = bench.into_spice().deck();
    let [output, loaded] = outputs(&deck);
    let ac = Ac::decade(100, 10.0, 100e3).probe(&output);
    let op = Op::new().probe(&loaded);
    let result = run_ac(deck.analysis(&ac).analysis(&op));
    let response = result.result(&ac).unwrap().response(&output).unwrap();
    for (frequency, expected) in [(100.0, -0.02), (1e3, -1.45), (1592.0, -3.01), (5e3, -10.4)] {
        let gain = response.gain_at(frequency).unwrap().db;
        println!("{frequency} Hz: {gain:.2} dB");
        assert_close("gain", gain, expected, 0.05);
    }
    let error = result.result(&op).unwrap().get(&loaded).unwrap() - V3V3 / 2.0;
    println!("with 10 kΩ: {:+.1} mV", error * 1e3);
    assert_close("with 10 kΩ", error, -16.3e-3, 0.3e-3);
}
