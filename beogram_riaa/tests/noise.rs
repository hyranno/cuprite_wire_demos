//! The noise of a channel with a pickup: how much there is, and where it comes from.
//!
//! The resistors have their thermal noise only, and the supply has none. The author has not measured the noise yet, and
//! gives no value.

mod common;

use beogram_riaa::{channel::Channel, parts::Resistor1206};
use common::{assert_close, ground, load, name, run, source, to_spice};
use cuprite_wire::{
    basic::Inductor0603,
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, SpiceNetlist,
        analysis::{Noise, NoiseByPartResult},
    },
};

/// Of the pickup, in Ω. With 500 mH, the assumption of `supply.rs`.
const PICKUP_RESISTANCE: f64 = 500.0;

/// What a pickup gives at 1 kHz and 5 cm/s by the design notes of the author, in V: the least of an MMC of
/// Bang & Olufsen, and a typical one with a moving magnet. Taken as RMS values.
const SIGNALS: [f64; 2] = [2.5e-3, 5e-3];

fn channel() -> SpiceNetlist {
    let mut c = CircuitBuilder::new();
    let channel = c.instantiate_subcircuit(Named("channel", Channel));
    let gnd = channel.gnd;
    ground(&mut c, gnd);
    let supply = IndependentSource::voltage(20.8);
    source(&mut c, "supply", supply, channel.supply, gnd);

    let [coil, generator] = [c.add_node(), c.add_node()];
    let resistance = Resistor1206::new(PICKUP_RESISTANCE.to_string());
    let signal = channel.pickup.signal;
    load(&mut c, "pickup_r", resistance, signal, coil);
    let inductance = Inductor0603::new("500m");
    load(&mut c, "pickup_l", inductance, coil, generator);
    let voltage = IndependentSource::voltage(0.0).with_ac(1.0);
    source(&mut c, "pickup", voltage, generator, channel.pickup.ret);

    let amplifier = Resistor1206::new("47k");
    load(&mut c, "amplifier", amplifier, channel.output, gnd);
    name(&mut c, channel.output, "OUT");
    to_spice(c)
}

/// From the voltage of the pickup to the output.
fn noise() -> NoiseByPartResult {
    let deck = channel().deck();
    let out = deck.voltage("/OUT").unwrap();
    let pickup = deck.source("/pickup").unwrap();
    let noise = Noise::decade(&out, &pickup, 50, 20.0, 20e3).by_part();
    run(deck.analysis(&noise)).unwrap().result(&noise).unwrap()
}

/// The noise density of one part, referred to the pickup, in nV/√Hz. Its share of the power is the same at the output
/// and at the input, and hardly changes within the narrow band that it is taken from.
fn density_at_the_pickup(noise: &NoiseByPartResult, part: &str, frequency: f64) -> f64 {
    let band = if frequency < 1e3 {
        frequency..frequency * 1.001
    } else {
        frequency / 1.001..frequency
    };
    let share = noise.contribution(part, band).unwrap().share;
    noise.total().input_density_at(frequency).unwrap() * 1e9 * share.sqrt()
}

/// In V/√Hz, at the 27 °C of ngspice.
fn thermal_noise(resistance: f64) -> f64 {
    (4.0 * 1.380649e-23 * 300.15 * resistance).sqrt()
}

#[test]
fn noise_of_a_channel_with_a_pickup() {
    let noise = noise();
    let all = noise.total();
    for contribution in noise.contributions(20.0..20e3).unwrap() {
        println!("{contribution}");
    }

    let output = all.integrated_output(20.0..20e3).unwrap();
    println!("output, 20 Hz to 20 kHz: {:.0} µV", output * 1e6);
    assert_close("output in µV", output * 1e6, 102.0, 2.0);

    let gain = all.output_density_at(1e3).unwrap() / all.input_density_at(1e3).unwrap();
    for (signal, expected) in SIGNALS.into_iter().zip([66.0, 72.0]) {
        let ratio = 20.0 * (signal * gain / output).log10();
        println!("{ratio:.1} dB below {} mV at the input", signal * 1e3);
        assert_close("signal to noise", ratio, expected, 0.3);
    }

    for (part, expected) in [
        ("/channel/amp", 0.76),
        ("/channel/r_bias", 0.14),
        ("/channel/r_gain1", 0.05),
        ("/pickup_r", 0.045),
    ] {
        let share = noise.contribution(part, 20.0..20e3).unwrap().share;
        assert_close(part, share, expected, 0.01);
    }
}

/// Referred to the pickup: the op-amp makes most of the noise at low frequencies. At high ones the inductance of the
/// pickup no longer shorts the noise of the 47 kΩ that load it.
#[test]
fn noise_density_at_the_pickup() {
    let noise = noise();
    for (frequency, expected, expected_of_op_amps) in [
        (20.0, 20.3, 19.8),
        (100.0, 12.2, 11.4),
        (1e3, 9.7, 8.5),
        (10e3, 21.1, 8.6),
        (20e3, 39.8, 12.4),
    ] {
        let all = noise.total().input_density_at(frequency).unwrap() * 1e9;
        let at = |part| density_at_the_pickup(&noise, part, frequency);
        let [op_amps, load] = ["/channel/amp", "/channel/r_bias"].map(at);
        println!(
            "{frequency} Hz: {all:.1} nV/√Hz, {op_amps:.1} of the op-amps, {load:.1} of the 47 kΩ"
        );
        assert_close("all", all, expected, 0.02 * expected);
        let tolerance = 0.02 * expected_of_op_amps;
        assert_close("op-amps", op_amps, expected_of_op_amps, tolerance);
    }

    // By hand at 1 kHz. The 47 kΩ are divided by the 3.18 kΩ of the pickup in parallel.
    for (part, by_hand) in [
        ("/channel/amp", 8.0 * (1.0f64 + 100.0 / 1e3).sqrt()),
        ("/pickup_r", thermal_noise(PICKUP_RESISTANCE) * 1e9),
        ("/channel/r_gain1", thermal_noise(590.0) * 1e9),
        ("/channel/r_bias", thermal_noise(47e3) * 1e9 * 3.18 / 47.0),
    ] {
        let simulated = density_at_the_pickup(&noise, part, 1e3);
        println!("{part} at 1 kHz: {simulated:.2} nV/√Hz, {by_hand:.2} by hand");
        assert_close(part, simulated, by_hand, 0.05 * by_hand);
    }
}
