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
        analysis::{Noise, NoiseResult},
        variation::Parameter,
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

fn without_op_amp_noise(netlist: &SpiceNetlist) -> SpiceNetlist {
    let noise = Parameter::Named("noise".into());
    netlist.with_changed("/channel/amp", noise, 0.0).unwrap()
}

/// From the voltage of the pickup to the output.
fn noise(netlist: SpiceNetlist) -> NoiseResult {
    let deck = netlist.deck();
    let out = deck.voltage("/OUT").unwrap();
    let pickup = deck.source("/pickup").unwrap();
    let noise = Noise::decade(&out, &pickup, 50, 20.0, 20e3);
    run(deck.analysis(&noise)).unwrap().result(&noise).unwrap()
}

/// In V/√Hz, at the 27 °C of ngspice.
fn thermal_noise(resistance: f64) -> f64 {
    (4.0 * 1.380649e-23 * 300.15 * resistance).sqrt()
}

#[test]
fn noise_of_a_channel_with_a_pickup() {
    let netlist = channel();
    let resistors = noise(without_op_amp_noise(&netlist));
    let all = noise(netlist);

    let rms = |r: &NoiseResult| r.integrated_output(20.0..20e3).unwrap();
    let output = rms(&all);
    println!("output, 20 Hz to 20 kHz: {:.0} µV", output * 1e6);
    assert_close("output in µV", output * 1e6, 102.0, 2.0);

    let gain = all.output_density_at(1e3).unwrap() / all.input_density_at(1e3).unwrap();
    for (signal, expected) in SIGNALS.into_iter().zip([66.0, 72.0]) {
        let ratio = 20.0 * (signal * gain / output).log10();
        println!("{ratio:.1} dB below {} mV at the input", signal * 1e3);
        assert_close("signal to noise", ratio, expected, 0.3);
    }

    // The sources are independent, so their powers add up.
    let op_amps = 1.0 - (rms(&resistors) / output).powi(2);
    println!("{:.0} % of the power from the op-amps", op_amps * 100.0);
    assert_close("share of the op-amps", op_amps, 0.76, 0.02);
}

/// Referred to the pickup: the op-amp makes most of the noise at low frequencies. At high ones the inductance of the
/// pickup no longer shorts the noise of the 47 kΩ that load it.
#[test]
fn noise_density_at_the_pickup() {
    let netlist = channel();
    let resistors = noise(without_op_amp_noise(&netlist));
    let all = noise(netlist);
    let pickup = thermal_noise(PICKUP_RESISTANCE) * 1e9;
    println!("the resistance of the pickup alone: {pickup:.1} nV/√Hz");
    for (frequency, expected, expected_of_resistors) in [
        (20.0, 20.3, 4.3),
        (100.0, 12.2, 4.3),
        (1e3, 9.7, 4.6),
        (10e3, 21.1, 19.2),
        (20e3, 39.8, 37.8),
    ] {
        let at = |r: &NoiseResult| r.input_density_at(frequency).unwrap() * 1e9;
        let (all, resistors) = (at(&all), at(&resistors));
        println!("{frequency} Hz: {all:.1} nV/√Hz, {resistors:.1} without the op-amps");
        assert_close("all", all, expected, 0.02 * expected);
        let tolerance = 0.02 * expected_of_resistors;
        assert_close("resistors", resistors, expected_of_resistors, tolerance);
        assert!(resistors > pickup);
    }

    // By hand at 1 kHz: the op-amp, the pickup, R104 (590 Ω), and the 47 kΩ with 3.18 kΩ of the pickup in parallel.
    let op_amp = 8.0 * (1.0f64 + 100.0 / 1e3).sqrt();
    let load = thermal_noise(47e3) * 1e9 * 3.18 / 47.0;
    let gain_resistor = thermal_noise(590.0) * 1e9;
    let by_hand = [op_amp, pickup, gain_resistor, load].map(|n| n * n);
    let by_hand = by_hand.iter().sum::<f64>().sqrt();
    let simulated = all.input_density_at(1e3).unwrap() * 1e9;
    assert_close("by hand", simulated, by_hand, 0.3);
}
