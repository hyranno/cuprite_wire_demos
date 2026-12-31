//! The converter while it switches: its losses, and what its parts get compared with their maximum ratings.
//!
//! The panel is a voltage behind 0.5 Ω, and the battery one behind 30 mΩ. The duty is fixed: the firmware is not here. Assumed,
//! as neither the original nor a datasheet has it: the inductance of the loop of the two MOSFETs (`lead` in
//! `models/parts.lib`), the resistance of the winding, and that nothing gets warm. The core has losses that are not here.

mod common;

use common::{
    V3V3, assert_close, assert_over, ground, name, pulses, run, source, supply, to_spice,
};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, SpiceNetlist,
        analysis::Tran,
        measure::Signal,
        options::{Method, SimOptions},
        stress::{Quantity, StressCheck, StressReport},
        variation::Parameter,
    },
};
use mppt_2420_hc::{
    dcdc::{BatteryFilter, HalfBridge, SolarInput},
    measurement::InductorCurrent,
};

/// Of the firmware: 70 kHz, and 300 ns between the MOSFETs.
const PERIOD: f64 = 1.0 / 70e3;
const DEAD_TIME: f64 = 300e-9;
/// The current of the inductor that the board is made for.
const CURRENT: f64 = 20.0;
const END: f64 = 150.0 * PERIOD;

struct Bench {
    /// At the terminals.
    solar: f64,
    battery: f64,
    /// Of the drain and of the source of each MOSFET. Four of them are in the loop.
    lead: f64,
}

impl Bench {
    fn new(solar: f64, battery: f64) -> Self {
        Bench {
            solar,
            battery,
            lead: 2.5e-9,
        }
    }

    /// The part of the period in which the upper MOSFET is on. 0.25 V are lost on the way at 20 A.
    fn duty(&self) -> f64 {
        (self.battery + 0.25) / self.solar
    }

    fn netlist(&self) -> SpiceNetlist {
        let mut c = CircuitBuilder::new();
        let half_bridge = c.instantiate_subcircuit(Named("half_bridge", HalfBridge));
        let input = c.instantiate_subcircuit(Named("solar_input", SolarInput));
        let sensor = c.instantiate_subcircuit(Named("inductor_current", InductorCurrent));
        let filter = c.instantiate_subcircuit(Named("battery_filter", BatteryFilter));
        let gnd = half_bridge.gnd;
        for block in [input.gnd, sensor.gnd, filter.gnd] {
            c.connect(block, gnd);
        }
        ground(&mut c, gnd);
        c.connect(input.solar_pos, half_bridge.solar_pos);
        c.connect(input.low_drive, half_bridge.low_drive);
        c.connect(sensor.inductor, half_bridge.inductor);
        c.connect(filter.inductor, half_bridge.inductor);
        c.connect(sensor.battery, filter.battery);

        let (duty, battery) = (self.duty(), filter.battery);
        let panel = self.solar + 0.5 * CURRENT * duty;
        supply(
            &mut c,
            "panel",
            panel,
            0.5,
            input.solar_pos,
            input.solar_neg,
        );
        let behind = self.battery - 0.03 * CURRENT;
        supply(&mut c, "battery", behind, 0.03, battery, gnd);
        let volts = IndependentSource::voltage;
        source(&mut c, "v12", volts(11.2), half_bridge.v12, gnd);
        source(&mut c, "v3v3", volts(V3V3), sensor.v3v3, gnd);
        source(&mut c, "dac", volts(1.024), sensor.reference, gnd);
        // The upper one first.
        let on = duty * PERIOD + DEAD_TIME;
        let high = pulses(DEAD_TIME, on - DEAD_TIME, PERIOD);
        let low = pulses(on + DEAD_TIME, PERIOD - on - DEAD_TIME - 20e-9, PERIOD);
        source(&mut c, "pwm_high", high, half_bridge.pwm.high, gnd);
        source(&mut c, "pwm_low", low, half_bridge.pwm.low, gnd);
        name(&mut c, input.solar_pos, "SOLAR");
        name(&mut c, battery, "BATTERY");

        // Starts near the steady state.
        let named = |name: &str| Parameter::Named(name.into());
        let mut netlist = to_spice(c);
        for (part, parameter, value) in [
            ("/half_bridge/c_solar1", "v0", self.solar),
            ("/half_bridge/c_solar2", "v0", self.solar),
            ("/battery_filter/c_bulk1", "v0", self.battery),
            ("/battery_filter/c_bulk2", "v0", self.battery),
            ("/half_bridge/l_main", "i0", CURRENT - 1.5),
            ("/half_bridge/q_high", "lead", self.lead),
            ("/half_bridge/q_low", "lead", self.lead),
        ] {
            netlist = netlist.with_changed(part, named(parameter), value).unwrap();
        }
        netlist
    }
}

struct Run {
    report: StressReport,
    /// The current of the inductor, by the voltage of the shunt.
    current: Signal,
    /// The voltage of the switch node.
    switch: Signal,
    /// The highest voltage at the gate of the lower MOSFET while the upper one is on.
    low_gate_off: f64,
    snubber: f64,
}

impl Run {
    fn value(&self, part: &str, quantity: Quantity) -> f64 {
        self.report.get(part, quantity).unwrap().value
    }
}

/// The last ten periods.
fn simulate(bench: &Bench) -> Run {
    let deck = bench.netlist().deck();
    let boot = 10.0;
    let deck = deck
        .initial_condition("/SOLAR", bench.solar)
        .and_then(|deck| deck.initial_condition("/BATTERY", bench.battery))
        .and_then(|deck| deck.initial_condition("/half_bridge/SHUNT_DCDC_P", bench.battery))
        .and_then(|deck| deck.initial_condition("/half_bridge/BOOT_SUPPLY", boot))
        .and_then(|deck| deck.initial_condition("/half_bridge/BOOT", boot))
        .unwrap()
        .options(SimOptions::new().method(Method::Gear));
    let window = END - 10.0 * PERIOD..END;
    let on_the_board = |part: &str| part.matches('/').count() == 2;
    let check = StressCheck::for_parts(deck.netlist(), on_the_board)
        .unwrap()
        .window(window.clone());
    let shunt = deck
        .voltage_between("/half_bridge/SHUNT_DCDC_P", "/BATTERY")
        .unwrap();
    let switch = deck.voltage("/half_bridge/SW_NODE").unwrap();
    let low_gate = deck.voltage("/half_bridge/LOW_GATE").unwrap();
    let tran = Tran::new(20e-9, END)
        .with_max_step(20e-9)
        .with_uic()
        .probes(check.probes())
        .probes([shunt.clone(), switch.clone(), low_gate.clone()]);
    let result = run(deck.analysis(&tran)).unwrap().result(&tran).unwrap();
    let report = check.report(&result).unwrap();
    let of = |probe| {
        result
            .signal(probe)
            .unwrap()
            .window(window.clone())
            .unwrap()
    };
    let shunt = of(&shunt);
    let amperes = shunt.values().iter().map(|volts| volts / 2e-3).collect();
    let current = Signal::new(shunt.scale().to_vec(), amperes).unwrap();
    let (switch, low_gate) = (of(&switch), of(&low_gate));
    let low_gate_off = std::iter::zip(switch.values(), low_gate.values())
        .filter(|(switch, _)| **switch > bench.solar / 2.0)
        .map(|(_, gate)| *gate)
        .fold(0.0, f64::max);
    let snubber = ["/half_bridge/r_snubber1", "/half_bridge/r_snubber2"]
        .map(|part| report.get(part, Quantity::Power).unwrap().value)
        .iter()
        .sum();
    Run {
        current,
        switch,
        low_gate_off,
        snubber,
        report,
    }
}

const Q_HIGH: &str = "/half_bridge/q_high";
const Q_LOW: &str = "/half_bridge/q_low";
const Q_REVERSE: &str = "/solar_input/q_reverse";
const C_SOLAR: [&str; 2] = ["/half_bridge/c_solar1", "/half_bridge/c_solar2"];
const SHUNT: &str = "/inductor_current/shunt";

/// What holds at each voltage: the losses of the MOSFETs are small for their heatsink, and only the capacitors of the solar
/// side get too much. Their ripple current is rated for 2.75 A (100 kHz, 105 °C). At 20 A they get
/// 20 A · √(duty · (1 - duty)) together, which is 9.6 A to 10 A here.
fn check(bench: &Bench) -> Run {
    let run = simulate(bench);
    let losses = [Q_HIGH, Q_LOW, Q_REVERSE, SHUNT].map(|part| run.value(part, Quantity::Power));
    println!(
        "{} V to {} V: {:.2} A with a ripple of {:.2} A. Upper MOSFET {:.2} W, lower {:.2} W, reverse {:.2} W, shunt {:.2} W, \
         snubber {:.2} W. Switch node up to {:.1} V, lower gate up to {:.2} V while it is off",
        bench.solar,
        bench.battery,
        run.current.average(),
        run.current.peak_to_peak(),
        losses[0],
        losses[1],
        losses[2],
        losses[3],
        run.snubber,
        run.switch.max().value,
        run.low_gate_off
    );
    assert_over(&run.report, &C_SOLAR);
    let current = run.current.average();
    assert_close("current", current, CURRENT, 1.6);
    let duty = bench.duty();
    let ripple = CURRENT * (duty * (1.0 - duty)).sqrt() / 2.0;
    for part in C_SOLAR {
        let simulated = run.value(part, Quantity::RmsCurrent);
        assert_close("ripple current", simulated, ripple, 0.4);
    }
    // The lowest threshold of the datasheet is 2 V, at 150 µA.
    assert!(run.low_gate_off < 2.0, "{}", run.low_gate_off);
    run
}

/// A panel of 60 cells and a battery of 12 V.
#[test]
fn battery_of_12_v() {
    let run = check(&Bench::new(36.0, 13.0));
    assert_close("upper MOSFET", run.value(Q_HIGH, Quantity::Power), 2.0, 0.5);
    assert_close("lower MOSFET", run.value(Q_LOW, Quantity::Power), 1.5, 0.4);
    assert_close("ripple", run.current.peak_to_peak(), 3.5, 0.5);
}

/// The original is made for 60 V and 10 A of the panel: this is nearly that.
#[test]
fn battery_of_24_v() {
    let run = check(&Bench::new(60.0, 26.0));
    assert_close("upper MOSFET", run.value(Q_HIGH, Quantity::Power), 3.5, 0.8);
    assert_close("lower MOSFET", run.value(Q_LOW, Quantity::Power), 1.4, 0.4);
    assert_close("ripple", run.current.peak_to_peak(), 6.0, 0.7);
}

/// The highest voltage of the panel, 80 V, with twice the assumed inductance of the loop too. The MOSFETs are for 100 V.
#[test]
fn highest_voltage() {
    for lead in [2.5e-9, 5e-9] {
        let run = check(&Bench {
            lead,
            ..Bench::new(80.0, 26.0)
        });
        for part in [Q_HIGH, Q_LOW] {
            let volts = run.value(part, Quantity::Voltage);
            println!("    {part} with {:.1} nH: {volts:.0} V", 4e9 * lead);
        }
    }
}
