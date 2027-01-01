//! The model of the relays in the circuits that its datasheet measures with.

mod common;

use common::{assert_close, change, ground, resistor, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, Waveform,
        analysis::{Dc, Tran},
        measure::Threshold,
    },
};
use scan2000_ssr::parts::Tlp3558a;

/// The datasheet: 1.64 V at 10 mA. The curve has about 1.36 V at 0.1 mA, 1.56 V at 5 mA and 1.88 V at 30 mA.
#[test]
fn led() {
    let mut c = CircuitBuilder::new();
    let relay = c.instantiate_part(Named("relay", Tlp3558a::new()));
    for node in [relay.cathode, relay.drain1, relay.drain2] {
        ground(&mut c, node);
    }
    let current = IndependentSource::current(0.0);
    source(&mut c, "current", current, relay.cathode, relay.anode);
    let deck = to_spice(c).deck();
    let led = deck.voltage(relay.anode).unwrap();
    let dc = Dc::new(&deck.source("/current").unwrap(), 0.1e-3, 30e-3, 0.1e-3).probe(&led);
    let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
    let led = result.signal(&led).unwrap();
    for (amperes, volts) in [(0.1e-3, 1.36), (5e-3, 1.56), (10e-3, 1.64), (30e-3, 1.88)] {
        assert_close("LED", led.value_at(amperes).unwrap(), volts, 0.015);
    }
}

/// 2.5 nA at 100 V and 40 nA at 200 V, in both directions.
#[test]
fn leakage() {
    let mut c = CircuitBuilder::new();
    let relay = c.instantiate_part(Named("relay", Tlp3558a::new()));
    for node in [relay.cathode, relay.anode, relay.drain2] {
        ground(&mut c, node);
    }
    let volts = IndependentSource::voltage(0.0);
    source(&mut c, "volts", volts, relay.drain1, relay.cathode);
    let deck = to_spice(c).deck();
    let current = deck.current("/volts").unwrap();
    let dc = Dc::new(&deck.source("/volts").unwrap(), -200.0, 200.0, 10.0).probe(&current);
    let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
    let current = result.signal(&current).unwrap();
    for (volts, amperes) in [(100.0, 2.5e-9), (150.0, 6e-9), (200.0, 40e-9)] {
        for sign in [1.0, -1.0] {
            let value = current.value_at(sign * volts).unwrap().abs();
            assert_close("leakage", value, amperes, 0.15 * amperes);
        }
    }
}

struct Times {
    on: f64,
    off: f64,
    ohms: f64,
}

/// 20 V behind 200 Ω, and a current of `amperes` in the LED for 5 ms.
fn switch(amperes: f64, parameters: &[(&str, f64)]) -> Times {
    const START: f64 = 0.1e-3;
    const END: f64 = START + 5e-3;
    let mut c = CircuitBuilder::new();
    let relay = c.instantiate_part(Named("relay", Tlp3558a::new()));
    for node in [relay.cathode, relay.drain2] {
        ground(&mut c, node);
    }
    let pulse = Waveform::Pwl(vec![
        (0.0, 0.0),
        (START, 0.0),
        (START + 1e-7, amperes),
        (END, amperes),
        (END + 1e-7, 0.0),
    ]);
    let pulse = IndependentSource::current(0.0).with_waveform(pulse);
    source(&mut c, "led", pulse, relay.cathode, relay.anode);
    resistor(&mut c, "led_dc", 1e6, relay.anode, relay.cathode);
    let supply = c.add_node();
    let volts = IndependentSource::voltage(20.0);
    source(&mut c, "supply", volts, supply, relay.cathode);
    resistor(&mut c, "load", 200.0, supply, relay.drain1);
    let deck = change(to_spice(c), ["/relay"], parameters).deck();
    let out = deck.voltage(relay.drain1).unwrap();
    let tran = Tran::new(1e-6, END + 2e-3).with_max_step(2e-6).probe(&out);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let out = result.signal(&out).unwrap();
    let low = out.value_at(END).unwrap();
    Times {
        on: out.first_crossing(Threshold::falling(2.0)).unwrap() - START,
        off: out.last_crossing(Threshold::rising(18.0)).unwrap() - END,
        ohms: low / ((20.0 - low) / 200.0),
    }
}

/// The typical and the highest times of the table, at 5 mA.
#[test]
fn switching_times() {
    for (on, off, ohms) in [(0.13e-3, 0.14e-3, 0.9), (1.0e-3, 0.5e-3, 2.0)] {
        let times = switch(5e-3, &[("ton", on), ("toff", off), ("ron", ohms)]);
        assert_close("on", times.on, on, 0.04 * on);
        assert_close("off", times.off, off, 0.04 * off);
        assert_close("resistance", times.ohms, ohms, 0.01);
    }
}

/// The curve of the datasheet: about 57 µs at 10 mA and 0.9 ms at 1 mA. The model is 15 % and 30 % off.
#[test]
fn more_current_is_faster() {
    for (amperes, on) in [(10e-3, 57e-6), (1e-3, 0.9e-3)] {
        let times = switch(amperes, &[]);
        println!("{} mA: {:.0} µs", amperes * 1e3, times.on * 1e6);
        assert_close("on", times.on, on, 0.35 * on);
    }
}
