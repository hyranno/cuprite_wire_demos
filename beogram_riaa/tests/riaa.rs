//! One channel: its response against the RIAA curve, over the tolerances of the parts too, and how long it takes
//! to settle after the power is switched on.

mod common;

use beogram_riaa::{channel::Channel, parts::Resistor1206};
use common::{Error, assert_close, ground, load, name, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, SpiceDeck, SpiceNetlist, Waveform,
        analysis::{Ac, Op, Tran},
        variation::{SampleResults, Samples},
    },
};

const SUPPLY: f64 = 20.8;

/// A channel with an ideal pickup, and an amplifier of 47 kΩ, as in the simulation of the author.
fn channel(supply: IndependentSource, pickup: IndependentSource) -> SpiceNetlist {
    let mut c = CircuitBuilder::new();
    let channel = c.instantiate_subcircuit(Named("channel", Channel));
    ground(&mut c, channel.gnd);
    source(&mut c, "supply", supply, channel.supply, channel.gnd);
    let ports = channel.pickup;
    source(&mut c, "pickup", pickup, ports.signal, ports.ret);
    let amplifier = Resistor1206::new("47k");
    load(&mut c, "amplifier", amplifier, channel.output, channel.gnd);
    name(&mut c, channel.output, "OUT");
    to_spice(c)
}

fn small_signal() -> SpiceNetlist {
    channel(
        IndependentSource::voltage(SUPPLY),
        IndependentSource::voltage(0.0).with_ac(1.0),
    )
}

/// The RIAA playback curve in dB, with its three time constants. Only differences of it have a meaning.
fn riaa(frequency: f64) -> f64 {
    let corner = |time_constant: f64| {
        let ratio = std::f64::consts::TAU * frequency * time_constant;
        10.0 * (1.0 + ratio * ratio).log10()
    };
    corner(318e-6) - corner(3180e-6) - corner(75e-6)
}

/// Where the response is compared with the curve.
const FREQUENCIES: [f64; 7] = [20.0, 50.0, 100.0, 300.0, 3e3, 10e3, 20e3];

#[derive(Debug)]
struct Response {
    /// At 1 kHz, in dB.
    gain: f64,
    /// From the curve at each of `FREQUENCIES`, in dB, with 0 at 1 kHz.
    deviation: [f64; FREQUENCIES.len()],
}

fn response(deck: SpiceDeck) -> Result<Response, Error> {
    let out = deck.voltage("/OUT")?;
    let ac = Ac::decade(50, 10.0, 100e3).probe(&out);
    let response = run(deck.analysis(&ac))?.result(&ac)?.response(&out)?;
    let db = |frequency| response.gain_at(frequency).expect("in the analysis").db;
    let gain = db(1e3);
    Ok(Response {
        gain,
        deviation: FREQUENCIES.map(|f| (db(f) - gain) - (riaa(f) - riaa(1e3))),
    })
}

/// The table of the author's README, and the gain of about 38 dB.
#[test]
fn nominal_response_is_that_of_the_author() {
    let nominal = response(small_signal().deck()).unwrap();
    println!("{nominal:?}");
    assert_close("gain at 1 kHz", nominal.gain, 38.3, 0.1);
    for (frequency, expected) in [
        (20.0, -0.63),
        (50.0, -0.08),
        (100.0, 0.03),
        (10e3, -0.02),
        (20e3, -0.03),
    ] {
        let index = FREQUENCIES.iter().position(|&f| f == frequency).unwrap();
        let deviation = nominal.deviation[index];
        assert_close(&format!("at {frequency} Hz"), deviation, expected, 0.01);
    }
}

/// With the tolerances of all parts of the channel at their worst, and in 200 random channels.
#[test]
fn response_over_the_tolerances() {
    let netlist = small_signal();
    type Metric = Box<dyn Fn(&Response) -> f64>;
    let deviations: Vec<Metric> = (0..FREQUENCIES.len())
        .map(|index| Box::new(move |r: &Response| r.deviation[index]) as Metric)
        .collect();
    let mut metrics: Vec<&dyn Fn(&Response) -> f64> = vec![&|r| r.gain];
    for metric in &deviations {
        metrics.push(metric);
    }
    let worst: SampleResults<Response> = Samples::nominal()
        .chain(Samples::one_at_a_time(&netlist))
        .run_with_worst_corners(&netlist, response, &metrics)
        .unwrap();
    let random = Samples::monte_carlo(&netlist, 200, 1)
        .run(&netlist, response)
        .unwrap();

    let gain = worst.stats(|r| r.gain);
    println!("gain: {:.2} to {:.2} dB", gain.min(), gain.max());
    assert!(gain.min() > 37.8 && gain.max() < 38.8, "{gain:?}");
    for (frequency, metric) in FREQUENCIES.iter().zip(&deviations) {
        let corners = worst.stats(metric);
        let draws = random.stats(metric);
        println!(
            "{frequency} Hz: worst {:+.2} to {:+.2} dB, 95 % of the random ones {:+.2} to {:+.2} dB",
            corners.min(),
            corners.max(),
            draws.quantile(0.025),
            draws.quantile(0.975),
        );
        assert!(corners.min() <= draws.min() && draws.max() <= corners.max());
        if *frequency >= 50.0 {
            assert!(corners.min() > -0.5 && corners.max() < 0.5, "{corners:?}");
        }
    }
    let sensitivities = worst.sensitivities(|r| r.deviation[5]);
    println!("at 10 kHz most from {}", sensitivities[0]);
    assert!(sensitivities[0].to_string().contains("/channel/c_shunt"));
}

/// The first stage has a gain of 1 at DC, so both outputs are near half of the supply.
#[test]
fn both_stages_are_biased_at_half_of_the_supply() {
    let netlist = small_signal();
    let deck = netlist.deck();
    let input = deck.voltage("/channel/FIRST_OUT").unwrap();
    let output = deck.voltage("/channel/SECOND_OUT").unwrap();
    let op = Op::new().probes([input.clone(), output.clone()]);
    let result = run(deck.analysis(&op)).unwrap().result(&op).unwrap();
    assert_close("first stage", result.get(&input).unwrap(), 10.4, 0.05);
    assert_close("second stage", result.get(&output).unwrap(), 9.97, 0.05);
}

/// C103 (220 µF) gets its 10 V only through R105 and R106. The first stage is at its upper limit until then, and
/// there is no sound for about 17 s after the power is switched on, longer than the longest mute delay. This is
/// not in the design notes of the author.
#[test]
fn channel_needs_17_seconds_after_power_on() {
    let power_on = Waveform::Pwl(vec![(0.0, 0.0), (10e-3, SUPPLY)]);
    let netlist = channel(
        IndependentSource::voltage(0.0).with_waveform(power_on),
        IndependentSource::voltage(0.0).with_waveform(Waveform::sin(0.0, 5e-3, 100.0)),
    );
    let deck = netlist.deck();
    let out = deck.voltage("/OUT").unwrap();
    let tran = Tran::new(0.5e-3, 30.0).with_max_step(0.5e-3).probe(&out);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let signal = result.signal(&out).unwrap();
    let swing = |from: f64, to: f64| signal.window(from..to).unwrap().peak_to_peak();
    let settled = swing(29.0, 30.0);
    println!("settled {settled} V, silent {} V", swing(10.0, 15.0));
    assert!(settled > 3.0);
    assert!(swing(10.0, 15.0) < settled / 1000.0);
    // When the first stage starts to work, the output jumps by volts.
    let jump = signal.window(16.0..20.0).unwrap().peak_to_peak();
    println!("jump {jump} V");
    assert!(jump > 1.5 * settled);
}
