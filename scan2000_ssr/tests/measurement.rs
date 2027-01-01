//! What the relays do to a measurement: all 44 of them, between the terminals of the channels and those of the multimeter.
//!
//! Assumed: the multimeter has 10 GΩ and its LO is at GND. The cables and the board itself are not here.

mod common;

use common::{V3V3, assert_close, change, ground, resistor, run, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    spice::{
        IndependentSource, SpiceNetlist,
        analysis::{Ac, Op},
    },
};
use scan2000_ssr::{
    relays::{Bank, Buses, Side},
    signals::Pair,
};

/// The relays of the board, connected as in `src/lib.rs`.
struct Bench {
    c: CircuitBuilder,
    gnd: Node,
    /// Channels 1 to 20.
    channels: Vec<Pair>,
    input: Pair,
    sense: Pair,
}

/// Which relays are closed.
#[derive(Default)]
struct Closed<'a> {
    channels: &'a [usize],
    bus2_input: bool,
    bus2_sense: bool,
}

impl Bench {
    fn new(closed: &Closed) -> Self {
        let mut c = CircuitBuilder::new();
        let bank1 = c.instantiate_subcircuit(Named("bank1", Bank { side: Side::Input }));
        let bank2 = c.instantiate_subcircuit(Named("bank2", Bank { side: Side::Sense }));
        let buses = c.instantiate_subcircuit(Named("buses", Buses));
        let gnd = buses.gnd;
        c.connect(bank1.gnd, gnd);
        c.connect(bank2.gnd, gnd);
        ground(&mut c, gnd);
        c.connect_interface(&bank1.bus, &buses.input);
        c.connect_interface(&bank2.bus, &buses.bus2);
        let controls = bank1.controls.into_iter().chain(bank2.controls);
        let channels = (1..).zip(controls);
        let channels =
            channels.map(|(n, node)| (format!("ch{n}"), node, closed.channels.contains(&n)));
        let others = [
            ("bus2_input".into(), buses.bus2_input, closed.bus2_input),
            ("bus2_sense".into(), buses.bus2_sense, closed.bus2_sense),
        ];
        for (name, node, closed) in channels.chain(others) {
            let volts = if closed { V3V3 } else { 0.0 };
            source(&mut c, &name, IndependentSource::voltage(volts), node, gnd);
        }
        Bench {
            c,
            gnd,
            channels: bank1.inputs.into_iter().chain(bank2.inputs).collect(),
            input: buses.input,
            sense: buses.sense,
        }
    }

    /// The multimeter at a pair of terminals.
    fn meter(&mut self, name: &str, pair: impl Fn(&Self) -> [Node; 2]) {
        let [hi, lo] = pair(self);
        resistor(&mut self.c, name, 10e9, hi, lo);
    }

    fn channel(&self, number: usize) -> [Node; 2] {
        let Pair { hi, lo } = self.channels[number - 1];
        [hi, lo]
    }

    fn netlist(self, parameters: &[(&str, f64)]) -> SpiceNetlist {
        let channels =
            (1..=2).flat_map(|bank| (1..=10).map(move |n| format!("/bank{bank}/channel{n}")));
        let others = ["/buses/to_input", "/buses/to_sense"].map(String::from);
        let relays: Vec<_> = channels
            .chain(others)
            .flat_map(|switch| ["hi", "lo"].map(|side| format!("{switch}/{side}")))
            .collect();
        assert_eq!(relays.len(), 44);
        change(
            to_spice(self.c),
            relays.iter().map(String::as_str),
            parameters,
        )
    }
}

/// The voltages of these nodes with DC.
fn voltages<const N: usize>(netlist: SpiceNetlist, nodes: [Node; N]) -> [f64; N] {
    let deck = netlist.deck();
    let probes = nodes.map(|node| deck.voltage(node).unwrap());
    let op = Op::new().probes(probes.clone());
    let result = run(deck.analysis(&op)).unwrap().result(&op).unwrap();
    probes.map(|probe| result.get(&probe).unwrap())
}

/// The resistance that the multimeter sees at `Input` with a short circuit at the channel: 1 mA through both wires.
fn lead_resistance(channel: usize, ohms: f64) -> f64 {
    let mut bench = Bench::new(&Closed {
        channels: &[channel],
        bus2_input: channel > 10,
        ..Closed::default()
    });
    let [hi, lo] = bench.channel(channel);
    bench.c.connect(hi, lo);
    let Pair { hi, lo } = bench.input;
    ground(&mut bench.c, lo);
    source(
        &mut bench.c,
        "current",
        IndependentSource::current(1e-3),
        lo,
        hi,
    );
    let [volts] = voltages(bench.netlist(&[("ron", ohms)]), [hi]);
    volts / 1e-3
}

/// Two wires: the channels 11 to 20 go through twice as many relays. The author's limit, from the manuals of the multimeters, is 5 Ω
/// for each wire in the lowest range.
#[test]
fn two_wires() {
    for (channel, relays) in [(1, 1.0), (11, 2.0)] {
        for ohms in [0.9, 2.0] {
            let both = lead_resistance(channel, ohms);
            println!("channel {channel}, {ohms} Ω: {both:.2} Ω");
            assert_close("resistance", both, 2.0 * relays * ohms, 0.02);
            assert!(both / 2.0 < 5.0);
        }
    }
}

/// Four wires: the resistance of the relays is not in the result, even with 2 Ω each.
#[test]
fn four_wires() {
    const RESISTOR: f64 = 100.0;
    let mut bench = Bench::new(&Closed {
        channels: &[1, 11],
        bus2_sense: true,
        ..Closed::default()
    });
    let [hi, lo] = bench.channel(1);
    let [sense_hi, sense_lo] = bench.channel(11);
    resistor(&mut bench.c, "resistor", RESISTOR, hi, lo);
    bench.c.connect(sense_hi, hi);
    bench.c.connect(sense_lo, lo);
    let Pair { hi, lo } = bench.input;
    ground(&mut bench.c, lo);
    source(
        &mut bench.c,
        "current",
        IndependentSource::current(1e-3),
        lo,
        hi,
    );
    bench.meter("meter", |bench| [bench.sense.hi, bench.sense.lo]);
    let sense = [bench.sense.hi, bench.sense.lo];
    let [hi, lo] = voltages(bench.netlist(&[("ron", 2.0)]), sense);
    let ohms = (hi - lo) / 1e-3;
    println!("{ohms:.6} Ω");
    assert_close("resistance", ohms, RESISTOR, 1e-4);
}

/// Channel 1 has 0 V behind 100 kΩ, and the channels 2 to 10 have 100 V. Their leakage makes a voltage at the resistance. The
/// highest leakage of the datasheet is 25 times the typical one. It is given for 200 V only: that the ratio is the same at 100 V is
/// assumed.
#[test]
fn leakage_of_open_channels() {
    let [typical, highest] = [1.0, 25.0].map(|leak| {
        let mut bench = Bench::new(&Closed {
            channels: &[1],
            ..Closed::default()
        });
        let Pair { hi, lo } = bench.input;
        ground(&mut bench.c, lo);
        let gnd = bench.gnd;
        let [first, first_lo] = bench.channel(1);
        resistor(&mut bench.c, "source", 100e3, first, first_lo);
        for channel in 2..=10 {
            let [hi, lo] = bench.channel(channel);
            let volts = IndependentSource::voltage(100.0);
            source(&mut bench.c, &format!("in{channel}"), volts, hi, lo);
            bench.c.connect(lo, gnd);
        }
        bench.meter("meter", |bench| [bench.input.hi, bench.input.lo]);
        let [volts] = voltages(bench.netlist(&[("leak", leak)]), [hi]);
        volts
    });
    println!("{:.2} mV, at most {:.0} mV", typical * 1e3, highest * 1e3);
    assert_close("typical", typical, 2.3e-3, 0.3e-3);
    assert_close("highest", highest, 57e-3, 7e-3);
}

/// Gains from channel 1, behind `ohms`, and from channel 2, which is open, to the multimeter.
fn gains(ohms: f64, active: usize, frequency: f64) -> f64 {
    let mut bench = Bench::new(&Closed {
        channels: &[1],
        ..Closed::default()
    });
    let Pair { hi, lo } = bench.input;
    ground(&mut bench.c, lo);
    let gnd = bench.gnd;
    for channel in 1..=10 {
        let [hi, lo] = bench.channel(channel);
        let volts = IndependentSource::voltage(0.0);
        let volts = if channel == active {
            volts.with_ac(1.0)
        } else {
            volts
        };
        let behind = bench.c.add_node();
        source(&mut bench.c, &format!("in{channel}"), volts, behind, lo);
        let resistance = if channel == 1 { ohms } else { 1.0 };
        resistor(&mut bench.c, &format!("r{channel}"), resistance, behind, hi);
        if channel != 1 {
            bench.c.connect(lo, gnd);
        }
    }
    bench.meter("meter", |bench| [bench.input.hi, bench.input.lo]);
    let deck = bench.netlist(&[]).deck();
    let out = deck.voltage(hi).unwrap();
    let ac = Ac::linear(1, frequency, frequency).probe(&out);
    let result = run(deck.analysis(&ac)).unwrap().result(&ac).unwrap();
    result.get(&out).unwrap()[0].norm()
}

/// An open relay is a capacitor of 110 pF: with 10 kΩ at the measured channel, 0.7 % of a voltage of 1 kHz at a neighbor arrives.
/// The nine of its bank load the measured channel with 1 nF: 1.6 kHz with 100 kΩ. The second bank adds little here, as nothing is
/// connected to it.
#[test]
fn capacitance_of_open_channels() {
    let neighbor = gains(10e3, 2, 1e3);
    println!("from a neighbor: {:.2} %", neighbor * 100.0);
    assert_close("neighbor", neighbor, 6.9e-3, 0.3e-3);
    let own = gains(100e3, 1, 1.6e3);
    println!("own channel with 100 kΩ at 1.6 kHz: {own:.3}");
    assert_close("own channel", own, 0.707, 0.03);
}
