//! The models of the parts, compared with their datasheets.

mod common;

use b_parasite::parts::{LightSensor, Ll4148, Mmbt3906};
use common::{assert_close, ground, resistor, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource,
        analysis::{Ac, Dc, Op},
        variation::Parameter,
    },
};

/// The curve: 0.41 V at 10 µA, 0.53 V at 0.1 mA, 0.69 V at 1 mA and 0.85 V at 10 mA.
#[test]
fn diode() {
    let mut c = CircuitBuilder::new();
    let diode = c.instantiate_part(Named("diode", Ll4148::new()));
    ground(&mut c, diode.k);
    let current = IndependentSource::current(0.0);
    source(&mut c, "current", current, diode.k, diode.a);
    let deck = to_spice(c).deck();
    let volts = deck.voltage(diode.a).unwrap();
    let dc = Dc::new(&deck.source("/current").unwrap(), 10e-6, 10e-3, 10e-6).probe(&volts);
    let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
    let volts = result.signal(&volts).unwrap();
    for (amps, expected) in [(10e-6, 0.41), (0.1e-3, 0.53), (1e-3, 0.69), (10e-3, 0.85)] {
        let volts = volts.value_at(amps).unwrap();
        println!("{amps:.0e} A: {volts:.3} V");
        assert_close("diode", volts, expected, 0.045);
    }
}

/// The curves at 1 V: 0.62 V, 0.68 V and 0.74 V, and a gain of 180.
#[test]
fn transistor() {
    for (amps, volts) in [(0.1e-3, 0.62), (1e-3, 0.68), (10e-3, 0.74)] {
        let mut c = CircuitBuilder::new();
        let transistor = c.instantiate_part(Named("transistor", Mmbt3906::new()));
        let gnd = c.add_node();
        ground(&mut c, gnd);
        c.connect(transistor.collector, gnd);
        // The emitter gets the current, and the base 1 V more than the collector less the base-emitter voltage.
        source(
            &mut c,
            "current",
            IndependentSource::current(amps),
            gnd,
            transistor.emitter,
        );
        source(
            &mut c,
            "base",
            IndependentSource::voltage(1.0 - volts),
            transistor.base,
            gnd,
        );
        let deck = to_spice(c).deck();
        let emitter = deck.voltage(transistor.emitter).unwrap();
        let base = deck.current("/base").unwrap();
        let op = Op::new().probe(&emitter).probe(&base);
        let result = run(deck.analysis(&op)).unwrap().result(&op).unwrap();
        let base_emitter = result.get(&emitter).unwrap() - (1.0 - volts);
        let gain = amps / result.get(&base).unwrap() - 1.0;
        println!("{amps:.0e} A: {base_emitter:.3} V, gain {gain:.0}");
        assert_close("base-emitter", base_emitter, volts, 0.01);
        assert_close("gain", gain, 180.0, 15.0);
    }
}

/// The curves of the capacitances of the transistor without current: about 6.5 pF, 4.5 pF and 3.3 pF at 0.1 V, 1 V and 5 V, for both junctions.
#[test]
fn capacitance_of_transistor() {
    for (volts, expected) in [(0.1, 6.5e-12), (1.0, 4.5e-12), (5.0, 3.3e-12)] {
        for junction in ["emitter", "collector"] {
            let mut c = CircuitBuilder::new();
            let transistor = c.instantiate_part(Named("transistor", Mmbt3906::new()));
            let (used, open) = match junction {
                "emitter" => (transistor.emitter, transistor.collector),
                _ => (transistor.collector, transistor.emitter),
            };
            ground(&mut c, used);
            // As good as open.
            resistor(&mut c, "open", 1e12, open, used);
            let bias = IndependentSource::voltage(volts).with_ac(1.0);
            source(&mut c, "bias", bias, transistor.base, used);
            let deck = to_spice(c).deck();
            let current = deck.current("/bias").unwrap();
            let ac = Ac::linear(1, 1e6, 1e6).probe(&current);
            let result = run(deck.analysis(&ac)).unwrap().result(&ac).unwrap();
            let farads = result.get(&current).unwrap()[0].norm() / (std::f64::consts::TAU * 1e6);
            println!("{junction}, {volts} V: {:.2} pF", farads * 1e12);
            assert_close("capacitance", farads, expected, 0.15 * expected);
        }
    }
}

/// 75 kΩ and 5 V, with 1000 lx of an incandescent lamp: 4.6 V. And 150 µA from white light at 5 V without a resistor.
#[test]
fn light_sensor() {
    for (ohms, amps, expected) in [(75e3, 520e-6, 4.6), (1.0, 150e-6, 150e-6)] {
        let mut c = CircuitBuilder::new();
        let sensor = c.instantiate_part(Named("sensor", LightSensor::new()));
        let gnd = c.add_node();
        ground(&mut c, gnd);
        source(
            &mut c,
            "supply",
            IndependentSource::voltage(5.0),
            sensor.collector,
            gnd,
        );
        resistor(&mut c, "load", ohms, sensor.emitter, gnd);
        let current = Parameter::Named("amps".into());
        let netlist = to_spice(c).with_changed("/sensor", current, amps).unwrap();
        let deck = netlist.deck();
        let out = deck.voltage(sensor.emitter).unwrap();
        let op = Op::new().probe(&out);
        let result = run(deck.analysis(&op)).unwrap().result(&op).unwrap();
        let out = result.get(&out).unwrap();
        println!("{ohms} Ω: {out:.6} V");
        assert_close("output", out, expected, 0.01 * expected);
    }
}
