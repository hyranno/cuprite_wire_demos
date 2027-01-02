//! The peaks of the radio, on a coin cell that is nearly empty.
//!
//! Assumed: the cell is a voltage with a resistance, and the radio sends three times 376 µs (47 bytes, as long as an advertisement gets) with
//! 0.5 ms between the beginnings. The peak is what the author measured, 17.6 mA. It is on for all of this time, without the
//! smaller current before and in between.

mod common;

use b_parasite::climate::ClimateSensor;
use common::{Error, assert_close, capacitor, ground, resistor, run, solve, source};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    netlist::DenyOptions,
    spice::{IndependentSource, SpiceOptions, analysis::Tran, devices::Behavioral, run_cases},
};

/// The highest current in the picture of the author (`code/samples/ble/media/power-profile/broadcasting-30.png`).
const PEAK: f64 = 17.6e-3;
/// The nRF52840 resets itself below this (Product Specification v1.1: 1.57 V to 1.63 V).
const RESET: f64 = 1.6;
/// The voltage at which the boards of a user usually stop (issue #149 of the original).
const REPORTED: f64 = 2.6;

/// How the current of the radio depends on the voltage.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Load {
    /// The same at each voltage.
    Current,
    /// The converter in the chip takes more current from a lower voltage, 17.6 mA at 3 V. Without losses, which is the worst case.
    Power,
}

#[derive(Debug, Clone, Copy)]
struct Bench {
    /// Without load.
    volts: f64,
    /// Inside of the cell.
    ohms: f64,
    load: Load,
    /// At the supply, in addition to the 100 nF of the board.
    farads: f64,
    /// Advertisements, 40 ms apart.
    times: u32,
}

impl Bench {
    /// The lowest voltage of the supply.
    fn lowest(&self) -> Result<f64, Error> {
        let mut c = CircuitBuilder::new();
        // It has the only capacitor of the supply. The sensor itself sleeps.
        let climate = c.instantiate_subcircuit(Named("climate", ClimateSensor));
        let (v3, gnd) = (climate.v3, climate.gnd);
        ground(&mut c, gnd);
        let inner = c.add_node();
        let volts = IndependentSource::voltage(self.volts);
        source(&mut c, "cell", volts, inner, gnd);
        resistor(&mut c, "inner", self.ohms, inner, v3);
        if self.farads > 0.0 {
            capacitor(&mut c, "added", self.farads, v3, gnd);
        }
        let current = match self.load {
            Load::Current => format!("{PEAK}"),
            // Limited, as the chip would be in reset long before.
            Load::Power => format!("{}/max(V(v3,gnd), 1)", PEAK * 3.0),
        };
        let pulses = (0..self.times).flat_map(|n| (0..3).map(move |channel| (n, channel)));
        let pulses = pulses.flat_map(|(n, channel)| {
            let start = 1e-3 + 40e-3 * f64::from(n) + 0.5e-3 * f64::from(channel);
            let end = start + 376e-6;
            [(start, 0), (start + 2e-6, 1), (end, 1), (end + 2e-6, 0)]
        });
        let pulses: Vec<_> = pulses.map(|(time, on)| format!("{time:.7} {on}")).collect();
        let radio = Behavioral::new(
            ["v3", "gnd"],
            [
                format!("V1 on gnd PWL(0 0 {})", pulses.join(" ")),
                format!("B1 v3 gnd I = V(on,gnd)*{current}"),
            ],
        );
        c.instantiate_connected(Named("radio", radio), [("v3", v3), ("gnd", gnd)]);
        let options = SpiceOptions::new().exclude_unsupported();
        let netlist = c.build(&()).to_netlist()?;
        let netlist = netlist.deny_warnings(&DenyOptions::default())?;
        let netlist = netlist.to_spice_with(&options)?;
        assert_eq!(netlist.excluded().len(), 1, "only the sensor");
        let deck = netlist.deny_warnings()?.deck();
        let supply = deck.voltage(v3)?;
        let end = 40e-3 * f64::from(self.times);
        let tran = Tran::new(20e-6, end).with_max_step(50e-6).probe(&supply);
        let result = run(deck.analysis(&tran))?.result(&tran)?;
        Ok(result.signal(&supply)?.min().value)
    }

    /// The resistance of the cell that the board just stands.
    fn limit(self) -> f64 {
        solve(RESET, 1.0, 10e3, |ohms| {
            Bench { ohms, ..self }.lowest().unwrap()
        })
    }
}

const BOARD: Bench = Bench {
    volts: REPORTED,
    ohms: 15.0,
    load: Load::Current,
    farads: 0.0,
    times: 1,
};

/// How low the supply gets. 10 Ω to 15 Ω is the resistance of a cell that is at most half empty, and 45 Ω that of an empty one (TI SWRA349,
/// figure 6: one cell of a cheap brand).
#[test]
fn voltage_at_the_peak() {
    let cells = [
        (3.0, 10.0),
        (2.8, 15.0),
        (2.8, 30.0),
        (2.8, 45.0),
        (2.6, 45.0),
    ];
    let benches: Vec<_> = cells
        .into_iter()
        .flat_map(|(volts, ohms)| [Load::Current, Load::Power].map(|load| (volts, ohms, load)))
        .map(|(volts, ohms, load)| Bench {
            volts,
            ohms,
            load,
            ..BOARD
        })
        .collect();
    let lowest = run_cases(&benches, Bench::lowest).unwrap();
    for (bench, lowest) in benches.iter().zip(lowest) {
        let Bench {
            volts, ohms, load, ..
        } = bench;
        if lowest < 1.0 {
            println!("{volts} V, {ohms} Ω, same {load:?}: breaks down");
        } else {
            println!("{volts} V, {ohms} Ω, same {load:?}: {lowest:.2} V");
        }
        if *load == Load::Current {
            // 100 nF do nothing in this time.
            assert_close("supply", lowest, volts - ohms * PEAK, 5e-3);
        }
    }
}

/// The resistance at which a cell with 2.6 V resets the chip, and what a capacitor changes. With 25 advertisements, as the firmware sends them in a
/// second, a large capacitor has to be charged again in between.
#[test]
fn resistance_that_stops_the_board() {
    let farads = [0.0, 4.7e-6, 22e-6, 47e-6, 100e-6];
    let benches: Vec<_> = farads
        .into_iter()
        .flat_map(|farads| [Load::Current, Load::Power].map(|load| (farads, load)))
        .map(|(farads, load)| Bench {
            farads,
            load,
            times: if farads > 0.0 { 25 } else { 1 },
            ..BOARD
        })
        .collect();
    let limits = run_cases(&benches, |bench| Ok::<_, Error>(bench.limit())).unwrap();
    for (bench, limit) in benches.iter().zip(&limits) {
        println!(
            "{:.1} µF more, same {:?}: {limit:.0} Ω",
            bench.farads * 1e6,
            bench.load
        );
    }
    // As the board is: 1 V at 17.6 mA, or 1 V at the 33 mA that the converter takes at 1.6 V. An empty cell has as much.
    assert_close("same current", limits[0], 57.0, 1.0);
    assert_close("same power", limits[1], 30.0, 1.0);
    // 4.7 µF, as the reference circuit of Nordic has and as may be in the module, are not enough to matter.
    assert!(limits[2] < 1.25 * limits[0] && limits[3] < 1.25 * limits[1]);
    // 47 µF are.
    assert!(limits[6] > 500.0 && limits[7] > 500.0);
}
