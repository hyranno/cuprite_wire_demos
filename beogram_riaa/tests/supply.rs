//! The regulator, and what is left of a ripple of the supply at the output of a channel.

mod common;

use beogram_riaa::{
    channel::Channel,
    parts::Resistor1206,
    supply::{Supply, SupplyPorts},
};
use common::{Error, assert_close, ground, load, name, run, source, to_spice};
use cuprite_wire::{
    basic::Inductor0603,
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, SpiceNetlist,
        analysis::{Ac, Dc, Op},
        variation::{Parameter, Samples, Variation},
    },
};

/// The unregulated supply of the turntable.
const INPUT: f64 = 30.0;

/// The regulator with the current of both op-amps, 4 mA for each of the four amplifiers.
fn regulator() -> SpiceNetlist {
    let mut c = CircuitBuilder::new();
    let supply = c.instantiate_subcircuit(Named("supply", Supply));
    let SupplyPorts {
        unregulated,
        gnd,
        regulated,
    } = supply;
    ground(&mut c, gnd);
    let input = IndependentSource::voltage(INPUT).with_ac(1.0);
    source(&mut c, "input", input, unregulated, gnd);
    let op_amps = IndependentSource::current(16e-3);
    source(&mut c, "op_amps", op_amps, regulated, gnd);
    name(&mut c, regulated, "OUT");
    to_spice(c)
}

/// The author has 20.8 V. The current of the adjust pin in R19 adds 0.2 V to it.
#[test]
fn output_voltage() {
    let netlist = regulator();
    let voltage = |deck: cuprite_wire::spice::SpiceDeck| {
        let out = deck.voltage("/OUT")?;
        let op = Op::new().probe(&out);
        Ok::<f64, Error>(run(deck.analysis(&op))?.result(&op)?.get(&out)?)
    };
    let results = Samples::nominal()
        .chain(Samples::corners(&netlist))
        .run(&netlist, voltage)
        .unwrap();
    let nominal = *results.values().next().unwrap();
    let range = results.stats(|v| *v);
    println!("{nominal} V, {} V to {} V", range.min(), range.max());
    assert_close("nominal", nominal, 21.07, 0.02);
    assert!(range.min() > 19.5 && range.max() < 22.7);
}

/// The author gives 23 V as the lowest input. The datasheet specifies the regulator from 3 V between input and
/// output on, which is 24.1 V.
#[test]
fn lowest_input_voltage() {
    let netlist = regulator();
    let deck = netlist.deck();
    let out = deck.voltage("/OUT").unwrap();
    let dc = Dc::new(&deck.source("/input").unwrap(), 20.0, 34.0, 0.1).probe(&out);
    let result = run(deck.analysis(&dc)).unwrap().result(&dc).unwrap();
    let at = |input| result.interpolate(&out, input).unwrap().unwrap();
    assert_close("change from 24.5 V to 34 V", at(34.0) - at(24.5), 0.0, 0.05);
    assert_close("at 23 V", at(23.0), 20.0, 0.05);
}

/// A magnetic pickup, 500 Ω and 500 mH. This is an assumption: the author says only that it is a typical one.
fn ripple(with_regulator: bool, reference: f64) -> [f64; 2] {
    let mut c = CircuitBuilder::new();
    let channel = c.instantiate_subcircuit(Named("channel", Channel));
    let gnd = channel.gnd;
    ground(&mut c, gnd);
    if with_regulator {
        let supply = c.instantiate_subcircuit(Named("supply", Supply));
        c.connect(supply.gnd, gnd);
        c.connect(supply.regulated, channel.supply);
        let input = IndependentSource::voltage(INPUT).with_ac(1.0);
        source(&mut c, "input", input, supply.unregulated, gnd);
    } else {
        let input = IndependentSource::voltage(20.8).with_ac(1.0);
        source(&mut c, "input", input, channel.supply, gnd);
    }
    let coil = c.add_node();
    let resistance = Resistor1206::new("500");
    load(&mut c, "pickup_r", resistance, channel.pickup.signal, coil);
    let inductance = Inductor0603::new("500m");
    load(&mut c, "pickup_l", inductance, coil, channel.pickup.ret);
    let amplifier = Resistor1206::new("47k");
    load(&mut c, "amplifier", amplifier, channel.output, gnd);
    name(&mut c, channel.output, "OUT");

    let derated = Variation::new().with("/channel/c_reference", Parameter::Value, reference);
    let netlist = to_spice(c).vary(&derated);
    let deck = netlist.deck();
    let out = deck.voltage("/OUT").unwrap();
    let ac = Ac::decade(50, 10.0, 1e3).probe(&out);
    let result = run(deck.analysis(&ac)).unwrap().result(&ac).unwrap();
    let response = result.response(&out).unwrap();
    [50.0, 100.0].map(|frequency| response.gain_at(frequency).unwrap().db)
}

/// From the regulated supply to the output: the author has -32 dB at 50 Hz and -42 dB at 100 Hz, with the 10 µF
/// that are left of C34 at 10 V.
#[test]
fn ripple_of_the_regulated_supply() {
    let [at_50, at_100] = ripple(false, 10.0 / 22.0);
    println!("{at_50} dB at 50 Hz, {at_100} dB at 100 Hz");
    assert_close("50 Hz", at_50, -32.0, 3.0);
    assert_close("100 Hz", at_100, -42.0, 1.5);
}

/// From the 30 V of the turntable, 1 V of ripple at 100 Hz is about 1 µV at the output.
#[test]
fn ripple_of_the_turntable() {
    let [_, at_100] = ripple(true, 10.0 / 22.0);
    println!("{at_100} dB at 100 Hz");
    assert!(at_100 < -110.0);
}
