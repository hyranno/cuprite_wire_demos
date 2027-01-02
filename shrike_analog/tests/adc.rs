//! The input of the ADCs up to the integrator, and their reference. The loop with the FPGA is not closed here.

mod common;

use common::{Bench, V3V3, assert_close, change, run, run_ac};
use cuprite_wire::spice::{
    IndependentSource, Waveform,
    analysis::{Ac, Dc, Op, Tran},
    measure::Threshold,
};

/// The board with a source at each input.
fn adcs(sources: [IndependentSource; 2]) -> Bench {
    let mut bench = Bench::new();
    bench.idle_adcs();
    for (i, source) in sources.into_iter().enumerate() {
        bench.idle_dac(i);
        let node = bench.ports.adcs[i].input;
        bench.drive(&format!("input{i}"), source, node);
    }
    bench
}

/// 15.9 kHz in the notes of the author.
#[test]
fn bandwidth() {
    let dc = IndependentSource::voltage(1.0);
    let deck = adcs([dc.clone().with_ac(1.0), dc]).into_spice().deck();
    let out = deck.voltage("/adc0/BUFFERED").unwrap();
    let ac = Ac::decade(100, 10.0, 1e6).probe(&out);
    let result = run_ac(deck.analysis(&ac)).result(&ac).unwrap();
    let response = result.response(&out).unwrap();
    for (frequency, expected) in [(1e3, -0.02), (5e3, -0.41), (15.9e3, -3.0), (50e3, -10.4)] {
        let gain = response.gain_at(frequency).unwrap().db;
        println!("{frequency} Hz: {gain:.2} dB");
        assert_close("gain", gain, expected, 0.1);
    }
}

/// The diode holds the pin of the amplifier within 1 V of the supply, its maximum rating. Below the ground only the diode in the
/// amplifier does, which stands 2 mA: down to about -20 V at the input.
#[test]
fn voltages_outside_the_supply() {
    let netlist = adcs([0.0, 1.0].map(IndependentSource::voltage)).into_spice();
    let deck = netlist.deck();
    let pin = deck.voltage("/adc0/FILTERED").unwrap();
    let out = deck.voltage("/adc0/BUFFERED").unwrap();
    let input = deck.current("/input0").unwrap();
    let supply = deck.current("/supply").unwrap();
    let dc = Dc::new(&deck.source("/input0").unwrap(), -20.0, 24.0, 0.1)
        .probes([&pin, &out, &input, &supply].map(Clone::clone));
    let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
    let at = |probe, volts| result.signal(probe).unwrap().value_at(volts).unwrap();
    for (volts, expected_pin, milliamperes) in [
        (-20.0, -0.72, -1.95),
        (-5.0, -0.68, -0.44),
        (5.0, 3.79, 0.13),
        (12.0, 3.89, 0.82),
        (24.0, 3.94, 2.03),
    ] {
        let (pin, current) = (at(&pin, volts), -at(&input, volts) * 1e3);
        let total = -at(&supply, volts) * 1e3;
        println!("{volts} V: pin {pin:.2} V, {current:.2} mA, supply {total:.2} mA");
        assert_close("pin", pin, expected_pin, 0.02);
        assert_close("current", current, milliamperes, 0.02);
        assert!(pin < V3V3 + 1.0 && current > -2.0);
        // The output stays at its limit: this amplifier does not reverse it.
        let limit = if volts > 0.0 { V3V3 } else { 0.0 };
        assert_close("output", at(&out, volts), limit, 5e-3);
    }
    // From here on the analog parts take less than what comes in, and the module has to take the rest.
    let signal = result.signal(&supply).unwrap();
    let crossing = signal.last_crossing(Threshold::rising(0.0)).unwrap();
    println!("the input supplies the analog parts from {crossing:.1} V on");
    assert_close("crossing", crossing, 10.8, 0.3);
}

/// The reverse current of the clamp diode goes through the 10 kΩ of the filter. `leak` is without the 9 nA of the diode itself.
#[test]
fn leakage_of_the_clamp_diode() {
    for (name, leak, expected) in [("25 °C", 5e-9, 0.14e-3), ("75 °C", 0.54e-6, 5.5e-3)] {
        let netlist = adcs([0.5, 2.8].map(IndependentSource::voltage)).into_spice();
        let deck = change(netlist, ["/adc0/d_clamp", "/adc1/d_clamp"], "leak", leak).deck();
        let outs = ["/adc0/BUFFERED", "/adc1/BUFFERED"].map(|net| deck.voltage(net).unwrap());
        let op = Op::new().probes(outs.iter().cloned());
        let result = run(deck.analysis(&op)).unwrap().result(&op).unwrap();
        for (out, input) in outs.iter().zip([0.5, 2.8]) {
            let error = result.get(out).unwrap() - input;
            println!("{name}, {input} V: {:+.2} mV", error * 1e3);
            assert_close("error", error, expected, 0.1e-3);
        }
    }
}

/// Half of the supply, which 5 kΩ and 100 nF delay by 0.5 ms. And what the analog parts take from the module.
#[test]
fn reference_after_power_on() {
    const ON: f64 = 100e-6;
    let ramp = Waveform::Pwl(vec![(0.0, 0.0), (ON, V3V3)]);
    let mut bench = Bench::with_supply(IndependentSource::voltage(0.0).with_waveform(ramp));
    bench.idle_adcs();
    for i in 0..2 {
        bench.idle_dac(i);
    }
    let deck = bench.into_spice().deck();
    let reference = deck.voltage("/VREF_1V65").unwrap();
    let supply = deck.current("/supply").unwrap();
    let tran = Tran::new(1e-6, 6e-3)
        .with_max_step(5e-6)
        .probes([reference.clone(), supply.clone()]);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let signal = result.signal(&reference).unwrap();
    let end = signal.value_at(6e-3).unwrap();
    assert_close("reference", end, 1.65, 0.1e-3);
    // 0.1 %.
    let settled = signal
        .first_crossing(Threshold::rising(1.65 * 0.999))
        .unwrap()
        - ON;
    let current = -result.signal(&supply).unwrap().value_at(6e-3).unwrap();
    println!("{:.1} ms, {:.2} mA", settled * 1e3, current * 1e3);
    assert_close("time", settled, 3.4e-3, 0.1e-3);
    assert_close("supply", current, 0.65e-3, 0.02e-3);
}
