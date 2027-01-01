//! The light sensor, with the pin of the microcontroller that supplies it.

mod common;

use b_parasite::light::LightSensor;
use common::{PIN_OHMS, assert_close, ground, resistor, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, SpiceDeck, Waveform,
        analysis::{Op, Probe, Tran},
        variation::Parameter,
    },
};

/// The typical current of the sensor for each lux (datasheet, page 4): fluorescent light or a white LED, and an incandescent lamp.
const WHITE: f64 = 0.15e-6;
const INCANDESCENT: f64 = 0.52e-6;

/// What the firmware makes of the voltage (`prstlib/src/adc.c`): 3.59 mA are 10 000 lx.
fn shown(volts: f64) -> f64 {
    10_000.0 * volts / 470.0 / 3.59e-3
}

/// One step of the ADC: 10 bits for 0.6 V, with a gain of 1/6.
const STEP: f64 = 6.0 * 0.6 / 1024.0;

fn bench(supply: IndependentSource, amps: f64) -> (SpiceDeck, Probe, Probe) {
    let mut c = CircuitBuilder::new();
    let light = c.instantiate_subcircuit(Named("light", LightSensor));
    ground(&mut c, light.gnd);
    let pin = c.add_node();
    source(&mut c, "supply", supply, pin, light.gnd);
    resistor(&mut c, "pin", PIN_OHMS, pin, light.signals.supply);
    let current = Parameter::Named("amps".into());
    let netlist = to_spice(c)
        .with_changed("/light/sensor", current, amps)
        .unwrap();
    let deck = netlist.deck();
    let level = deck.voltage(light.signals.level).unwrap();
    let current = deck.current("/supply").unwrap();
    (deck, level, current)
}

/// The voltage for the ADC and the current from the cell, with a light that lets the sensor conduct `amps`.
fn measure(volts: f64, amps: f64) -> (f64, f64) {
    let (deck, level, current) = bench(IndependentSource::voltage(volts), amps);
    let op = Op::new().probe(&level).probe(&current);
    let result = run(deck.analysis(&op)).unwrap().result(&op).unwrap();
    (result.get(&level).unwrap(), -result.get(&current).unwrap())
}

/// The sensor sees the red of a lamp much better than white light, so that the number depends on the kind of light.
#[test]
fn kinds_of_light() {
    for (kind, per_lux, factor) in [("white", WHITE, 0.42), ("incandescent", INCANDESCENT, 1.45)] {
        for lux in [300.0, 1000.0, 3000.0] {
            let (volts, _) = measure(3.0, per_lux * lux);
            let shown = shown(volts);
            println!(
                "{kind}, {lux} lx: {:.0} mV, shown as {shown:.0} lx",
                volts * 1e3
            );
            assert_close("shown", shown / lux, factor, 0.02);
        }
        let step = STEP / 470.0 / per_lux;
        println!("{kind}: one step of the ADC is {step:.0} lx");
    }
    assert_close("step", STEP / 470.0 / WHITE, 50.0, 1.0);
}

/// The highest value, which depends on the voltage of the cell: the sensor, its resistor and the pin share it.
#[test]
fn brightest() {
    for (volts, expected) in [(3.0, 10_750.0), (2.5, 8_700.0), (2.0, 6_650.0)] {
        // Much more than the circuit can conduct.
        let (level, current) = measure(volts, 20e-3);
        let shown = shown(level);
        println!("{volts} V: at most {shown:.0} lx, {:.1} mA", current * 1e3);
        assert_close("highest", shown, expected, 150.0);
    }
}

/// The firmware waits for 10 ms after it turns the sensor on, and then turns it off.
#[test]
fn supply() {
    let amps = WHITE * 1000.0;
    let on = Waveform::Pulse {
        initial: 0.0,
        pulsed: 3.0,
        delay: 1e-3,
        rise: 1e-7,
        fall: 1e-7,
        width: f64::INFINITY,
        period: f64::INFINITY,
    };
    let (deck, level, _) = bench(IndependentSource::voltage(0.0).with_waveform(on), amps);
    let tran = Tran::new(10e-6, 11e-3).probe(&level);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let level = result.signal(&level).unwrap();
    let settled = level.settling_time(level.final_value(), STEP / 4.0);
    println!("settled after {:.2} ms", (settled.unwrap() - 1e-3) * 1e3);
    assert!(settled.unwrap() < 2e-3);
    let (_, off) = measure(0.0, amps);
    assert_close("current while it is off", off, 0.0, 1e-9);
}
