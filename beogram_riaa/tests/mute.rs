//! The mute relay: how long it waits before it lets the sound through, and how fast it cuts it off.

mod common;

use beogram_riaa::{mute::Mute, parts::Resistor1206};
use common::{Error, assert_close, ground, load, name, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, SpiceDeck, SpiceNetlist, Waveform, analysis::Tran, measure::Threshold,
        variation::Samples,
    },
};

/// The high level of `RELAY_ON` that the author assumes.
const RELAY_ON: f64 = 17.0;
const ON: f64 = 0.1;
const OFF: f64 = 14.0;
/// The time that `RELAY_ON` takes to change.
const EDGE: f64 = 0.1e-3;

/// The block with 1 V behind 100 Ω, as the output of a channel has, at both contacts.
fn bench(delay_setting: f64) -> SpiceNetlist {
    let mut c = CircuitBuilder::new();
    let mute = c.instantiate_subcircuit(Named("mute", Mute { delay_setting }));
    let gnd = mute.gnd;
    ground(&mut c, gnd);
    let supply = IndependentSource::voltage(21.0);
    source(&mut c, "supply", supply, mute.supply, gnd);
    name(&mut c, mute.supply, "SUPPLY");
    let relay_on = Waveform::Pwl(vec![
        (0.0, 0.0),
        (ON, 0.0),
        (ON + EDGE, RELAY_ON),
        (OFF, RELAY_ON),
        (OFF + EDGE, 0.0),
    ]);
    let relay_on = IndependentSource::voltage(0.0).with_waveform(relay_on);
    source(&mut c, "relay_on", relay_on, mute.relay_on, gnd);
    for (channel, contact) in [("LEFT", mute.left), ("RIGHT", mute.right)] {
        name(&mut c, contact, channel);
        let signal = c.add_node();
        let output = IndependentSource::voltage(1.0);
        source(&mut c, &format!("signal_{channel}"), output, signal, gnd);
        let resistor = Resistor1206::new("100");
        let part = format!("r_{channel}");
        load(&mut c, &part, resistor, signal, contact);
    }
    to_spice(c)
}

#[derive(Debug)]
struct Muting {
    /// From `RELAY_ON` high to the opening of the contacts.
    delay: f64,
    /// From `RELAY_ON` low to their closing.
    cut: f64,
    /// What is left of 1 V while muted.
    muted: f64,
    coil: f64,
}

fn muting(deck: SpiceDeck) -> Result<Muting, Error> {
    let [left, right] = [deck.voltage("/LEFT")?, deck.voltage("/RIGHT")?];
    let coil = deck.voltage_between("/SUPPLY", "/mute/COIL")?;
    let tran = Tran::new(1e-3, OFF + 0.1).with_max_step(2e-3).probes([
        left.clone(),
        right.clone(),
        coil.clone(),
    ]);
    let result = run(deck.analysis(&tran))?.result(&tran)?;
    let (left, right) = (result.signal(&left)?, result.signal(&right)?);
    let [on, off] = [Threshold::rising(0.5), Threshold::falling(0.5)];
    let opened = left.first_crossing(on).ok_or("never opens")?;
    let closed = left.last_crossing(off).ok_or("never closes")?;
    assert_close("right", right.first_crossing(on).unwrap(), opened, 1e-3);
    Ok(Muting {
        delay: opened - ON,
        cut: closed - OFF,
        muted: left.value_at(ON / 2.0).unwrap(),
        coil: result.interpolate(&coil, OFF - 0.1)?.unwrap(),
    })
}

/// The author has about 1 s and 8 s at the ends of the trimmer.
#[test]
fn delay_is_set_with_the_trimmer() {
    for (setting, expected) in [(0.0, 0.62), (0.5, 4.2), (1.0, 7.75)] {
        let muting = muting(bench(setting).deck()).unwrap();
        println!("{setting}: {muting:?}");
        assert_close("delay", muting.delay, expected, 0.1);
        // The contacts close within the 3 ms that the datasheet allows the relay, so nothing else delays them.
        assert!(muting.cut < 3e-3, "{muting:?}");
        assert!(muting.muted < 1.1e-3, "{muting:?}");
        // At 23 °C the relay may need 19.2 V.
        assert!(muting.coil > 19.2 * 1.04, "{muting:?}");
    }
}

/// Mostly from C33, a ceramic capacitor of 20 %.
#[test]
fn delay_over_the_tolerances() {
    let netlist = bench(1.0);
    let results = Samples::corners(&netlist).run(&netlist, muting).unwrap();
    let delay = results.stats(|m| m.delay);
    println!("{:.2} s to {:.2} s", delay.min(), delay.max());
    assert!(delay.min() > 6.0 && delay.max() < 9.7, "{delay:?}");
}
