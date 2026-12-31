//! The supplies of the board, and the switch of the load with the charge pump that it needs. The converter for 3.3 V is
//! averaged (see `models/parts.lib`).
//!
//! Assumed: 50 mA for the microcontroller and what else needs 3.3 V, and that a bipolar transistor and the MOSFET of the load
//! are typical ones at 25 °C, unless a test says something else.

mod common;

use common::{
    V3V3, assert_close, assert_over, ground, name, resistor, run, source, supply, to_spice,
};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, SpiceNetlist, Waveform,
        analysis::{SweepResult, Tran},
        measure::{Signal, Threshold},
        stress::{Quantity, StressCheck, StressReport},
        variation::Parameter,
    },
};
use mppt_2420_hc::{
    load_switch::{LoadCurrent, LoadSwitch},
    supply::{ChargePump, Selector, Supply3v3, Supply12v},
};

/// Of the firmware: the charge pump gets 5 kHz from the start on, also while the load is off.
const PUMP_PERIOD: f64 = 200e-6;
/// The charge of the gates of both MOSFETs at each period of 70 kHz, and what the driver itself needs: 88 nC each.
const DRIVER: f64 = 2.0 * 88e-9 * 70e3 + 0.5e-3;

struct Bench {
    /// `Err`: the battery has switched itself off, and the capacitors of the battery side start with these volts.
    battery: Result<f64, f64>,
    solar: f64,
    /// Ohms: with the capacitors of the solar side it decides how fast the voltage of the panel comes.
    panel: f64,
    /// When the pump starts.
    pump: f64,
    /// The current of the gate driver from the supply of 12 V.
    driver: f64,
    /// Ohms.
    load: f64,
    /// The load is on from the first time to the second.
    on: (f64, f64),
    /// Of the MOSFET of the load: see `models/parts.lib`.
    vto: f64,
    kp: f64,
}

/// For what the MOSFET of the load does near its threshold: 2.7 V at 150 µA (typical).
const TYPICAL_THRESHOLD: (f64, f64) = (2.7, 44.0);
/// The lowest one of the datasheet.
const LOWEST_THRESHOLD: (f64, f64) = (2.0, 44.0);

impl Bench {
    fn battery(volts: f64) -> Self {
        Bench {
            battery: Ok(volts),
            solar: if volts < 20.0 { 36.0 } else { 60.0 },
            panel: 0.5,
            pump: 1e-3,
            driver: DRIVER,
            load: 1e6,
            on: (1.0, 2.0),
            vto: TYPICAL_THRESHOLD.0,
            kp: TYPICAL_THRESHOLD.1,
        }
    }

    fn netlist(&self) -> SpiceNetlist {
        let mut c = CircuitBuilder::new();
        let selector = c.instantiate_subcircuit(Named("selector", Selector));
        let v3v3 = c.instantiate_subcircuit(Named("supply_3v3", Supply3v3));
        let v12 = c.instantiate_subcircuit(Named("supply_12v", Supply12v));
        let pump = c.instantiate_subcircuit(Named("charge_pump", ChargePump));
        let sensor = c.instantiate_subcircuit(Named("load_current", LoadCurrent));
        let switch = c.instantiate_subcircuit(Named("load_switch", LoadSwitch));
        let gnd = selector.gnd;
        for block in [v3v3.gnd, v12.gnd, pump.gnd, sensor.gnd, switch.gnd] {
            c.connect(block, gnd);
        }
        ground(&mut c, gnd);
        c.connect(v3v3.input, selector.out);
        c.connect(v12.input, selector.out);
        c.connect(pump.v12, v12.v12);
        c.connect(pump.battery, selector.battery);
        c.connect(sensor.battery, selector.battery);
        c.connect(sensor.v3v3, v3v3.v3v3);
        c.connect(sensor.supply, switch.supply);
        c.connect(selector.charge_pump, pump.out);
        c.connect(switch.charge_pump, pump.out);

        supply(
            &mut c,
            "panel",
            self.solar,
            self.panel,
            selector.solar_pos,
            gnd,
        );
        let bulk = ["C1 p i 1.12m".to_string(), "R1 i n 14m".to_string()];
        common::lines(&mut c, "solar_bulk", bulk, selector.solar_pos, gnd);
        // The capacitors of the battery side, and the dividers that measure.
        let battery = selector.battery;
        let volts = self.battery.unwrap_or_else(|volts| volts);
        let bulk = [format!("C1 p n 1.36m ic={volts}")];
        common::lines(&mut c, "bulk", bulk, battery, gnd);
        resistor(&mut c, "divider", 105.6e3, battery, gnd);
        if self.battery.is_ok() {
            supply(&mut c, "battery", volts, 0.01, battery, gnd);
        }
        resistor(&mut c, "mcu", 66.0, v3v3.v3v3, gnd);
        let driver = [format!(
            "B1 p n I = {}*tanh(max(0, V(p,n) - 6.4))",
            self.driver
        )];
        common::lines(&mut c, "driver", driver, v12.v12, gnd);
        resistor(&mut c, "load", self.load, switch.load, gnd);

        let clock = Waveform::Pulse {
            initial: 0.0,
            pulsed: V3V3,
            delay: self.pump,
            rise: 50e-9,
            fall: 50e-9,
            width: PUMP_PERIOD / 2.0,
            period: PUMP_PERIOD,
        };
        let clock = IndependentSource::voltage(0.0).with_waveform(clock);
        source(&mut c, "clock", clock, pump.clock, gnd);
        // The pin is low for on.
        let (on, off) = self.on;
        let disable = Waveform::Pwl(vec![
            (0.0, V3V3),
            (on, V3V3),
            (on + 1e-6, 0.0),
            (off, 0.0),
            (off + 1e-6, V3V3),
        ]);
        let disable = IndependentSource::voltage(V3V3).with_waveform(disable);
        source(&mut c, "disable", disable, switch.disable, gnd);
        for (node, net) in [
            (battery, "BATTERY"),
            (selector.out, "INPUT"),
            (v12.v12, "V12"),
            (v3v3.v3v3, "V3V3"),
            (pump.out, "PUMP"),
            (switch.load, "LOAD"),
        ] {
            name(&mut c, node, net);
        }
        let named = |name: &str| Parameter::Named(name.into());
        to_spice(c)
            .with_changed("/load_switch/q_load", named("vto"), self.vto)
            .unwrap()
            .with_changed("/load_switch/q_load", named("kp"), self.kp)
            .unwrap()
    }
}

struct Run {
    result: SweepResult,
    report: StressReport,
    probes: Vec<(&'static str, cuprite_wire::spice::analysis::Probe)>,
    end: f64,
}

impl Run {
    fn signal(&self, net: &str) -> Signal {
        let (_, probe) = self.probes.iter().find(|(name, _)| *name == net).unwrap();
        self.result.signal(probe).unwrap()
    }

    /// The average over the last period of the pump.
    fn steady(&self, net: &str) -> f64 {
        let last = self.end - PUMP_PERIOD..self.end;
        self.signal(net).window(last).unwrap().average()
    }

    fn power(&self, part: &str) -> f64 {
        self.report.get(part, Quantity::Power).unwrap().value
    }
}

/// The report is about the last two periods of the pump.
fn simulate(bench: &Bench, end: f64) -> Run {
    let deck = bench.netlist().deck();
    let on_the_board = |part: &str| part.matches('/').count() == 2;
    let check = StressCheck::for_parts(deck.netlist(), on_the_board)
        .unwrap()
        .window(end - 2.0 * PUMP_PERIOD..end);
    let mut probes: Vec<_> = ["BATTERY", "INPUT", "V12", "V3V3", "PUMP", "LOAD"]
        .into_iter()
        .map(|net| (net, deck.voltage(format!("/{net}")).unwrap()))
        .collect();
    probes.push(("GATE", deck.voltage("/load_switch/GATE").unwrap()));
    let tran = Tran::new(2e-6, end)
        .with_max_step(5e-6)
        .with_uic()
        .probes(check.probes())
        .probes(probes.iter().map(|(_, probe)| probe.clone()));
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let report = check.report(&result).unwrap();
    Run {
        result,
        report,
        probes,
        end,
    }
}

const T_12V: &str = "/supply_12v/q";
const R_ZENER: &str = "/supply_12v/r_zener";
const Q_LOAD: &str = "/load_switch/q_load";

/// While the load is on, the charge pump is about 8 V above the battery, and the board is supplied from the battery.
#[test]
fn supplied_from_the_battery() {
    for (battery, v12) in [(12.8, 10.8), (28.8, 11.3)] {
        let run = simulate(
            &Bench {
                on: (5e-3, 1.0),
                ..Bench::battery(battery)
            },
            40e-3,
        );
        let input = run.steady("INPUT");
        println!(
            "battery {battery} V, load on: input {input:.1} V, 12 V supply {:.2} V, {:.3} W in its transistor, pump {:+.1} V",
            run.steady("V12"),
            run.power(T_12V),
            run.steady("PUMP") - battery
        );
        assert_over(&run.report, &[]);
        assert_close("input", input, battery - 0.8, 0.2);
        assert_close("3.3 V", run.steady("V3V3"), 3.29, 0.02);
        // The gate driver needs 8 V.
        assert_close("12 V", run.steady("V12"), v12, 0.3);
    }
}

/// While the load is off, its switch takes 0.3 mA from the charge pump, more than the pump can deliver at its full voltage:
/// 10 nF at 5 kHz are like 20 kΩ. The 4 V to 6 V that are left do not turn on the transistor T2, which should switch the
/// supply from the panel to the battery. It needs about 6.6 V, by R65 and R19. So the 12 V come from the panel, and the
/// transistor T10 for them gets more than the 0.225 W that it is for, at the current that the MOSFETs need at 70 kHz.
#[test]
fn supplied_from_the_panel_while_the_load_is_off() {
    for (battery, input, power, over) in [
        (12.8, 33.5, 0.29, &[T_12V][..]),
        // The resistor of the Zener diode has 0.11 W, slightly more than usual ones of its size are for.
        (28.8, 45.4, 0.45, &[T_12V, R_ZENER]),
    ] {
        let run = simulate(&Bench::battery(battery), 40e-3);
        let pump = run.steady("PUMP") - battery;
        println!(
            "battery {battery} V, load off: input {:.1} V, {:.3} W in the transistor for 12 V, pump {pump:+.1} V",
            run.steady("INPUT"),
            run.power(T_12V)
        );
        assert_over(&run.report, over);
        assert!(pump < 6.6, "{pump}");
        assert_close("input", run.steady("INPUT"), input, 1.0);
        assert_close("transistor", run.power(T_12V), power, 0.03);
        assert_close("3.3 V", run.steady("V3V3"), 3.29, 0.02);
    }
}

/// The battery has switched itself off, and the capacitors are empty. The panel starts the board. T2 turns on before the
/// charge pump runs, as the 12 V come through its diodes too. The battery side is at 0 V, so T2 pulls the input down until
/// the 12 V are only 7.7 V. The input stays between 7 V and 9 V, which is enough for 3.3 V. The gate driver starts at 7.4 V
/// at the latest, and is meant for 8 V or more.
#[test]
fn start_from_the_panel() {
    let bench = Bench {
        battery: Err(0.0),
        solar: 60.0,
        // About 12 A, that fill the capacitors.
        panel: 5.0,
        pump: 20e-3,
        // The converter does not run yet.
        driver: 0.8e-3,
        ..Bench::battery(0.0)
    };
    let run = simulate(&bench, 60e-3);
    let started = |net| run.signal(net).window(10e-3..).unwrap();
    let (input, v12, v3v3) = (started("INPUT"), started("V12"), started("V3V3"));
    println!(
        "input {:.1} V to {:.1} V, 12 V supply {:.1} V to {:.1} V, 3.3 V supply at least {:.2} V",
        input.min().value,
        input.max().value,
        v12.min().value,
        v12.max().value,
        v3v3.min().value
    );
    assert!(input.min().value > 6.0, "{:?}", input.min());
    assert!(input.max().value < 10.0, "{:?}", input.max());
    assert_close("12 V", v12.average(), 7.7, 0.3);
    assert!(v3v3.min().value > 3.2, "{:?}", v3v3.min());
}

/// A load of 20 A. The gate gets about 7 V more than the load, and the MOSFET is on within some tenths of a millisecond.
#[test]
fn load_on() {
    let (on, off) = (20e-3, 40e-3);
    for battery in [12.8, 28.8] {
        let bench = Bench {
            load: battery / 20.0,
            on: (on, off),
            // The model with the right resistance.
            vto: 3.33,
            kp: 110.0,
            ..Bench::battery(battery)
        };
        let run = simulate(&bench, 45e-3);
        let load = run.signal("LOAD");
        let rises = load
            .last_crossing(Threshold::rising(battery / 2.0))
            .unwrap()
            - on;
        let falls = load
            .last_crossing(Threshold::falling(battery / 2.0))
            .unwrap()
            - off;
        let at = off - 0.1e-3;
        let volts = load.value_at(at).unwrap();
        let gate = run.signal("GATE").value_at(at).unwrap() - volts;
        println!(
            "battery {battery} V: on after {:.0} µs, off after {:.0} µs, gate {gate:.1} V, {:.0} mV lost",
            rises * 1e6,
            falls * 1e6,
            (battery - volts) * 1e3
        );
        assert!((10e-6..500e-6).contains(&rises), "{rises}");
        assert!((1e-6..100e-6).contains(&falls), "{falls}");
        assert!(gate > 6.0, "{gate}");
        // The shunt, the MOSFET and 10 mΩ of the battery.
        assert_close("lost", battery - volts, 0.33, 0.05);
    }
}

/// A load of 5 Ω that is off. As the charge pump goes on, R58 (100 kΩ) and R59 (10 kΩ) keep the gate at a tenth of the
/// battery voltage: with a battery of 24 V nearly at the threshold of the MOSFET, or above it. The load is then not off, and
/// the MOSFET gets hot with a current of tens to hundreds of milliamperes.
#[test]
fn load_off() {
    for (battery, (vto, kp), expected) in [
        (12.8, TYPICAL_THRESHOLD, 0.0),
        (12.8, LOWEST_THRESHOLD, 0.0),
        (28.8, TYPICAL_THRESHOLD, 0.06),
        (28.8, LOWEST_THRESHOLD, 0.18),
    ] {
        let load = 5.0;
        let bench = Bench {
            load,
            vto,
            kp,
            ..Bench::battery(battery)
        };
        let run = simulate(&bench, 40e-3);
        let current = run.steady("LOAD") / load;
        println!(
            "battery {battery} V, threshold {vto} V: gate {:.2} V, {:.0} mA in the load, {:.1} W in the MOSFET",
            run.steady("GATE"),
            current * 1e3,
            run.power(Q_LOAD)
        );
        assert_close("current", current, expected, 0.02);
    }
}
