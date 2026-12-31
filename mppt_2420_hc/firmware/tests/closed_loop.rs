//! The original firmware charges a battery through the circuit.
//!
//! The dividers, the current amplifiers, the reverse protection, the filter of the battery side, the inductor and the switch
//! of the load are the blocks of the board. The two MOSFETs of the converter are averaged over a period, so there is no ripple: what
//! happens within a period is in `mppt_2420_hc/tests/half_bridge.rs`. The supplies of the board are ideal. The charge
//! pump is a source with the voltage and the resistance that `mppt_2420_hc/tests/supply.rs` finds.
//!
//! Assumed: the panel, the battery and the fuse (see [`Bench`]).
//!
//! These tests need the firmware (`build.py`): `MPPT_FIRMWARE=<zephyr.exe> cargo test -p mppt_2420_hc_firmware -- --ignored`

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    spice::{
        SpiceNetlist,
        analysis::Tran,
        cosim::DeviceModels,
        devices::Behavioral,
        measure::{Signal, Threshold},
        options::{Method, SimOptions},
        variation::Parameter,
    },
};
use mppt_2420_hc::{
    dcdc::{BatteryFilter, SolarInput},
    load_switch::{LoadCurrent, LoadSwitch},
    measurement::{InductorCurrent, Voltage},
    parts::{MainInductor, between},
};
use mppt_2420_hc_firmware::{
    BATTERY_OVERVOLTAGE, Charger, Control, Firmware, LOAD_SHEDDING, LOAD_VOLTAGE_DIP, Status,
    UPPER_MOSFET_SHORT, mcu,
};

/// Never.
const NEVER: f64 = 1e6;
/// Of a panel of 60 cells for 250 W, in full sun: the current when shorted, the voltage without a load, and the voltage that
/// makes the bend of the curve fit 30.5 V and 8.2 A at the maximum power.
const SUN: f64 = 8.72;
const PANEL_OPEN: f64 = 37.6;
const PANEL_BEND: f64 = 2.5;

/// The firmware needs a point each millisecond. A quarter of this changes nothing that is tested here.
const MAX_STEP: f64 = 1e-3;

struct Bench {
    /// The short-circuit current of the panel at some times, with straight lines between them.
    sun: Vec<(f64, f64)>,
    /// The voltage of the battery without a current, at the start.
    battery: f64,
    /// How much charge raises it by 1 V, in coulombs. A battery of 50 Ah has about 100 000. Some tests take much less, to have
    /// it full or empty within seconds instead of hours.
    farads: f64,
    /// Of the battery and its cables. An AGM battery of 100 Ah has about 5 mΩ.
    ohms: f64,
    /// Ohms.
    load: f64,
    /// When these happen: the battery is disconnected, the upper MOSFET fails and conducts, the load has a short circuit.
    battery_off: f64,
    mosfet_short: f64,
    load_short: f64,
    /// Ohms.
    short: f64,
}

impl Default for Bench {
    fn default() -> Self {
        Bench {
            sun: vec![(0.0, SUN)],
            battery: 12.8,
            farads: 100e3,
            ohms: 15e-3,
            load: 12.0,
            battery_off: NEVER,
            mosfet_short: NEVER,
            load_short: NEVER,
            short: 10e-3,
        }
    }
}

const NETS: [&str; 7] = [
    "SOLAR",
    "PANEL_W",
    "BATTERY",
    "CELLS",
    "LOAD",
    "INDUCTOR_A",
    "BATTERY_A",
];

impl Bench {
    /// Of the panel side: the panel has charged it, if there is sun.
    fn start_volts(&self) -> f64 {
        if self.sun[0].1 > 0.0 { PANEL_OPEN } else { 0.0 }
    }

    fn netlist(&self) -> SpiceNetlist {
        let mut c = CircuitBuilder::new();
        let input = c.instantiate_subcircuit(Named("solar_input", SolarInput));
        let v_solar = c.instantiate_subcircuit(Named("v_solar", Voltage { lower: "2.2k" }));
        let v_battery = c.instantiate_subcircuit(Named("v_battery", Voltage { lower: "5.6k" }));
        let inductor = c.instantiate_subcircuit(Named("inductor_current", InductorCurrent));
        let filter = c.instantiate_subcircuit(Named("battery_filter", BatteryFilter));
        let load_current = c.instantiate_subcircuit(Named("load_current", LoadCurrent));
        let load_switch = c.instantiate_subcircuit(Named("load_switch", LoadSwitch));
        let mcu = c.instantiate_part(Named("mcu", mcu()));

        let sun: String = self
            .sun
            .iter()
            .map(|(time, amperes)| format!(" {time} {amperes}"))
            .collect();
        let event = |name: &str, time: f64| {
            format!(
                "V{name} {name} gnd PWL(0 0 {} 0 {} 1)",
                time + 1e-6,
                time + 2e-6
            )
        };
        let (battery, farads, ohms) = (self.battery, self.farads, self.ohms);
        let bench = Behavioral::new(
            [
                "solar_pos",
                "solar_neg",
                "gnd",
                "sw",
                "battery",
                "load",
                "shunt",
                "duty",
                "converter",
                "low_drive",
                "v3v3",
                "dac",
                "pump",
                "panel_w",
                "cells",
                "inductor_a",
                "battery_a",
            ],
            [
                // The panel. Less sun gives a slightly lower voltage too.
                format!("Vsun sun gnd PWL({})", sun.trim()),
                format!(
                    "Bpanel solar_neg solar_pos I = V(sun,gnd) \
                     - {SUN}*exp(min((V(solar_pos,solar_neg) - {PANEL_OPEN})/{PANEL_BEND}, 3))"
                ),
                format!(
                    "Bw panel_w gnd V = V(solar_pos,solar_neg)*(V(sun,gnd) \
                     - {SUN}*exp(min((V(solar_pos,solar_neg) - {PANEL_OPEN})/{PANEL_BEND}, 3)))"
                ),
                // C1 and C2, 560 µF and 27 mΩ each.
                format!("Csolar solar_pos cs 1.12m ic={}", self.start_volts()),
                "Rsolar cs gnd 13.5m".into(),
                // The average of the switch node, while the MOSFETs switch. 4 mΩ of the one that is on.
                "Bbridge x gnd V = V(duty,gnd)*V(solar_pos,gnd)".into(),
                "Vx x y 0".into(),
                "Son y sw converter gnd bridge".into(),
                "Bin solar_pos gnd I = V(duty,gnd)*i(Vx)".into(),
                ".model bridge SW(VT=0.5 VH=0 RON=4m ROFF=1e8)".into(),
                "Dhigh sw solar_pos body".into(),
                "Dlow gnd sw body".into(),
                ".model body D(Is=5e-11 N=1.05 Rs=3m)".into(),
                event("mosfet", self.mosfet_short),
                "Sshort solar_pos sw mosfet gnd bridge".into(),
                // The driver of the lower MOSFET, whose pulses hold the reverse protection on.
                "Bdrive low_drive gnd V = 11*V(converter,gnd)".into(),
                // The battery, with its fuse of 25 A. It melts at 1000 A²s, and carries 28 A forever.
                format!("Ccells cells gnd {farads} ic={battery}"),
                format!("Rcells cells b1 {ohms}"),
                "Vbattery b1 b2 0".into(),
                event("off", self.battery_off),
                "Soff b2 b3 gnd off connected".into(),
                "Bheat gnd heat I = max(0, i(Vbattery)*i(Vbattery) - 800)".into(),
                "Cheat heat gnd 1 ic=0".into(),
                "Rheat heat gnd 1e9".into(),
                // Then its resistance rises within 1 ms.
                "Bmelt gnd melt I = 500*(1 + tanh(V(heat,gnd) - 1000))".into(),
                "Cmelt melt gnd 1 ic=0".into(),
                "Rmelt melt gnd 1e9".into(),
                "Bfuse b3 battery I = V(b3,battery)/(3m*exp(20*min(1, V(melt,gnd))))".into(),
                ".model connected SW(VT=-0.5 VH=0 RON=1m ROFF=1e8)".into(),
                "Bbattery battery_a gnd V = -i(Vbattery)".into(),
                "Binductor inductor_a gnd V = V(shunt,battery)/2m".into(),
                format!("Rload load gnd {}", self.load),
                event("fault", self.load_short),
                "Sfault load gnd fault gnd fault_model".into(),
                format!(
                    ".model fault_model SW(VT=0.5 VH=0 RON={} ROFF=1e8)",
                    self.short
                ),
                "V3v3 v3v3 gnd 3.3".into(),
                "Vdac dac gnd 1.024".into(),
                "Bpump p0 gnd V = V(battery,gnd) + 8".into(),
                "Rpump p0 pump 14k".into(),
            ],
        );
        let bench = c.instantiate_part(Named("bench", bench));

        let gnd = bench["gnd"];
        c.label(gnd, NetLabel::global("GND"));
        for node in [
            input.gnd,
            v_solar.gnd,
            v_battery.gnd,
            inductor.gnd,
            filter.gnd,
            load_current.gnd,
            load_switch.gnd,
            mcu["gnd"],
        ] {
            c.connect(node, gnd);
        }
        between(
            &mut c,
            "l_main",
            MainInductor::new(),
            bench["sw"],
            bench["shunt"],
        );
        let connections: [(Node, &str); 20] = [
            (input.solar_pos, "solar_pos"),
            (input.solar_neg, "solar_neg"),
            (input.low_drive, "low_drive"),
            (v_solar.voltage, "solar_pos"),
            (v_battery.voltage, "battery"),
            (inductor.inductor, "shunt"),
            (inductor.battery, "battery"),
            (inductor.v3v3, "v3v3"),
            (inductor.reference, "dac"),
            (filter.inductor, "shunt"),
            (filter.battery, "battery"),
            (load_current.battery, "battery"),
            (load_current.v3v3, "v3v3"),
            (load_switch.load, "load"),
            (load_switch.charge_pump, "pump"),
            (mcu["duty"], "duty"),
            (mcu["converter"], "converter"),
            (bench["solar_pos"], "solar_pos"),
            (bench["battery"], "battery"),
            (bench["load"], "load"),
        ];
        for (node, pin) in connections {
            if node != bench[pin] {
                c.connect(node, bench[pin]);
            }
        }
        for (node, other) in [
            (load_switch.supply, load_current.supply),
            (mcu["v_solar"], v_solar.out),
            (mcu["v_battery"], v_battery.out),
            (mcu["i_inductor"], inductor.out),
            (mcu["i_load"], load_current.out),
            (mcu["load_disable"], load_switch.disable),
        ] {
            c.connect(node, other);
        }
        for (pin, net) in [
            ("solar_pos", "SOLAR"),
            ("panel_w", "PANEL_W"),
            ("battery", "BATTERY"),
            ("cells", "CELLS"),
            ("load", "LOAD"),
            ("shunt", "SHUNT"),
            ("inductor_a", "INDUCTOR_A"),
            ("battery_a", "BATTERY_A"),
        ] {
            c.label(bench[pin], NetLabel::local(net));
        }
        c.label(load_current.supply, NetLabel::local("SUPPLY"));
        for pin in ["panel_w", "cells", "inductor_a", "battery_a"] {
            c.no_connect(bench[pin]);
        }

        let spice = c.build(&()).to_netlist().unwrap().to_spice().unwrap();
        assert!(spice.warnings().is_empty(), "{:?}", spice.warnings());
        let v0 = || Parameter::Named("v0".into());
        ["/battery_filter/c_bulk1", "/battery_filter/c_bulk2"]
            .into_iter()
            .fold(spice, |spice, part| {
                spice.with_changed(part, v0(), battery).unwrap()
            })
    }

    fn run(&self, seconds: f64) -> Run {
        let deck = [
            ("/BATTERY", self.battery),
            ("/SHUNT", self.battery),
            ("/SUPPLY", self.battery),
            ("/SOLAR", self.start_volts()),
        ]
        .into_iter()
        .fold(self.netlist().deck(), |deck, (net, volts)| {
            deck.initial_condition(net, volts).unwrap()
        })
        // The currents here are amperes, and with the default of 1 pA ngspice stops. So it does with its default for the
        // error of a step (`trtol`), in a steady state.
        .options(
            SimOptions::new()
                .method(Method::Gear)
                .abstol(1e-6)
                .other("trtol", "20"),
        );
        let probes = NETS.map(|net| deck.voltage(format!("/{net}")).unwrap());
        let tran = Tran::new(MAX_STEP, seconds)
            .with_max_step(MAX_STEP)
            .with_uic()
            .probes(probes.clone());
        let mut firmware = Firmware::start();
        let simulation = deck
            .analysis(&tran)
            .run_with(DeviceModels::new().with("mcu", &mut firmware))
            .unwrap();
        assert!(
            simulation.warnings().is_empty(),
            "{:?}",
            simulation.warnings()
        );
        let result = simulation.result(&tran).unwrap();
        println!("{}", firmware.console());
        Run {
            signals: probes.map(|probe| result.signal(&probe).unwrap()),
            log: std::mem::take(&mut firmware.log),
        }
    }
}

struct Run {
    signals: [Signal; NETS.len()],
    log: Vec<Status>,
}

impl Run {
    fn signal(&self, net: &str) -> &Signal {
        let index = NETS.iter().position(|name| *name == net).unwrap();
        &self.signals[index]
    }

    fn average(&self, net: &str, range: std::ops::Range<f64>) -> f64 {
        self.signal(net).window(range).unwrap().average()
    }

    fn first(&self, what: impl Fn(&Status) -> bool) -> Option<&Status> {
        self.log.iter().find(|status| what(status))
    }

    fn last(&self) -> &Status {
        self.log.last().unwrap()
    }
}

/// The highest power of the panel, in watts.
fn maximum_power(sun: f64) -> f64 {
    let power = |volts: f64| volts * (sun - SUN * ((volts - PANEL_OPEN) / PANEL_BEND).exp());
    (0..4000)
        .map(|i| power(f64::from(i) * 0.01))
        .fold(0.0, f64::max)
}

fn assert_close(what: &str, value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value}, expected {expected} ± {tolerance}"
    );
}

/// The firmware finds the maximum power of the panel, and again after a cloud has come at 30 s.
#[test]
#[ignore = "needs the firmware: see build.py"]
fn maximum_power_point() {
    let cloud = 3.5;
    let run = Bench {
        sun: vec![(0.0, SUN), (30.0, SUN), (31.0, cloud)],
        ..Bench::default()
    }
    .run(60.0);
    let start = run.first(|status| status.converter_on).unwrap().time;
    let highest = 0.99 * maximum_power(SUN);
    let found = run
        .signal("PANEL_W")
        .first_crossing(Threshold::rising(highest));
    let found = found.unwrap() - start;
    println!("starts at {start:.1} s, 99 % of the power {found:.1} s later");
    assert!(found < 6.0, "{found}");
    for (range, sun) in [(20.0..29.0, SUN), (50.0..59.0, cloud)] {
        let (power, highest) = (run.average("PANEL_W", range.clone()), maximum_power(sun));
        println!("{sun} A: {power:.1} W of {highest:.1} W");
        assert!(power > 0.995 * highest);
        assert_eq!(run.last().control, Control::MaximumPower);
    }
}

/// A panel of 375 W could give 28 A. The firmware stays at 20 A, just within the 20.48 A that the ADC can measure.
#[test]
#[ignore = "needs the firmware: see build.py"]
fn too_large_a_panel() {
    let run = Bench {
        sun: vec![(0.0, 13.0)],
        ..Bench::default()
    }
    .run(20.0);
    let current = run.signal("INDUCTOR_A").window(12.0..19.0).unwrap();
    println!(
        "{:.2} A to {:.2} A",
        current.min().value,
        current.max().value
    );
    assert_close("current", current.average(), 20.0, 0.3);
    assert!(current.max().value < 20.48);
    assert!(
        run.log
            .iter()
            .any(|status| status.control == Control::BatteryCurrent)
    );
}

/// The battery gets full: 14.4 V until its current is small, then 13.8 V. In between the converter is off, until the load has
/// taken some charge. At the end the panel supplies the load, and the battery has no current.
#[test]
#[ignore = "needs the firmware: see build.py"]
fn full_battery() {
    let run = Bench {
        battery: 14.0,
        farads: 200.0,
        load: 2.0,
        ..Bench::default()
    }
    .run(125.0);
    let [topping, float] = [Charger::Topping, Charger::Float]
        .map(|state| run.first(|status| status.charger == state).unwrap().time);
    let highest = run.signal("BATTERY").window(3.0..).unwrap().max().value;
    let (volts, amperes) = (
        run.average("BATTERY", 118.0..124.0),
        run.average("BATTERY_A", 118.0..124.0),
    );
    println!(
        "topping at {topping:.1} s, float at {float:.1} s, at most {highest:.2} V, at the end {volts:.2} V and {amperes:.2} A"
    );
    assert!(topping < float);
    assert_close(
        "topping",
        run.average("BATTERY", float - 5.0..float - 1.0),
        14.4,
        0.05,
    );
    assert!(highest < 14.7, "{highest}");
    assert!(run.last().converter_on);
    assert_close("float", volts, 13.8, 0.05);
    assert_close("current of the battery", amperes, 0.0, 0.3);
}

/// The battery is disconnected while it gets 18 A, and there is no load. The firmware looks at the voltage each millisecond, and
/// stops the converter as soon as it is 20 % too high in two of them.
#[test]
#[ignore = "needs the firmware: see build.py"]
fn battery_disconnected() {
    let off = 10.0;
    let run = Bench {
        load: 1e3,
        battery_off: off,
        ..Bench::default()
    }
    .run(10.5);
    let stopped = run
        .first(|status| status.time > off && !status.converter_on)
        .unwrap();
    let highest = run.signal("BATTERY").window(off..).unwrap().max().value;
    println!(
        "stopped after {:.0} ms, at most {highest:.1} V",
        (stopped.time - off) * 1e3
    );
    assert!(stopped.time - off < 10e-3);
    assert_eq!(stopped.errors, BATTERY_OVERVOLTAGE);
    // The capacitors are for 35 V.
    assert!(highest < 20.0, "{highest}");
}

/// Night, and a load of 1 Ω. The firmware switches it off at 11.7 V, less what the resistance of the battery takes. It assumes
/// 45 mΩ for this.
#[test]
#[ignore = "needs the firmware: see build.py"]
fn empty_battery() {
    let run = Bench {
        sun: vec![(0.0, 0.0)],
        farads: 100.0,
        load: 1.0,
        ..Bench::default()
    }
    .run(16.0);
    let off = run
        .first(|status| status.load_errors != 0)
        .expect("the load is switched off");
    assert_eq!(off.load_errors, LOAD_SHEDDING);
    assert!(!run.last().load_on);
    let before = off.time - 2e-3;
    let volts = run.signal("BATTERY").value_at(before).unwrap();
    let amperes = -run.signal("BATTERY_A").value_at(before).unwrap();
    println!("off at {:.1} s, {volts:.2} V and {amperes:.1} A", off.time);
    assert_close("voltage", volts, 11.7 - 0.045 * amperes, 0.05);
}

/// Two short circuits of the load. The one takes so much that the voltage of the battery falls by more than 20 %, and the
/// firmware switches it off within milliseconds. With the other one, and a better battery, the voltage stays above that. Then only the
/// measured current is left, which the firmware looks at each 0.1 s and after a filter: the fuse is faster.
///
/// The board has a divider for a comparator that would find both above 55 A (`mppt_2420_hc/tests/measurement.rs`). The firmware
/// does not use it on this board.
#[test]
#[ignore = "needs the firmware: see build.py"]
fn short_circuit() {
    let at = 6.05;
    let run = |ohms, short| {
        let bench = Bench {
            sun: vec![(0.0, 0.0)],
            load: 1e3,
            ohms,
            load_short: at,
            short,
            ..Bench::default()
        };
        let run = bench.run(6.4);
        let off = run.first(|status| status.time > at && !status.load_on);
        let off = off.expect("the load is switched off").time - at;
        let current = run.signal("BATTERY_A").window(at..).unwrap();
        let highest = -current.min().value;
        let end = current.last_crossing(Threshold::rising(-50.0)).unwrap() - at;
        println!(
            "{:.0} mΩ: {highest:.0} A until {:.1} ms, switched off at {:.1} ms",
            short * 1e3,
            end * 1e3,
            off * 1e3
        );
        let battery = run.signal("BATTERY").final_value();
        (run.last().load_errors, end, off, battery)
    };
    let (errors, end, off, battery) = run(15e-3, 10e-3);
    assert_eq!(errors, LOAD_VOLTAGE_DIP);
    assert!(end < 5e-3 && off < 5e-3, "{end} {off}");
    assert!(battery > 12.0, "the fuse has not melted: {battery}");

    let (_, end, off, battery) = run(5e-3, 50e-3);
    assert!((15e-3..50e-3).contains(&end), "{end}");
    assert!(off > end, "{off}");
    assert!(battery < 1.0, "the fuse has melted: {battery}");
}

/// The upper MOSFET conducts all the time, so the panel charges the battery without a limit. The firmware finds a current while
/// the converter is off, and turns on the lower MOSFET 20 s later, to melt the fuse.
///
/// It takes the current at its start for zero, though. If the MOSFET is already broken then, it finds nothing.
#[test]
#[ignore = "needs the firmware: see build.py"]
fn broken_upper_mosfet() {
    let run = |mosfet_short| {
        Bench {
            battery: 14.4,
            farads: 600.0,
            mosfet_short,
            ..Bench::default()
        }
        .run(37.0)
    };
    // The firmware has measured the zero at 0.5 s.
    let later = run(1.5);
    let found = later
        .first(|status| status.errors & UPPER_MOSFET_SHORT != 0)
        .expect("the firmware finds the broken MOSFET")
        .time;
    let forced = later.first(|status| status.converter_on).unwrap();
    println!(
        "found at {found:.1} s, lower MOSFET on at {:.1} s",
        forced.time
    );
    assert!(found < 15.0, "{found}");
    assert_eq!(forced.duty, 0.0);
    assert_close("time to the fuse", forced.time - found, 21.0, 1.5);
    let current = later.average("BATTERY_A", 36.0..36.9);
    assert_close("current after the fuse", current, 0.0, 0.01);

    let before = run(0.1);
    let current = before.average("BATTERY_A", 30.0..36.0);
    let volts = before.signal("BATTERY").final_value();
    println!("broken from the start: not found, {current:.1} A, {volts:.2} V");
    assert!(before.log.iter().all(|status| status.errors == 0));
    assert!(before.log.iter().all(|status| !status.converter_on));
    assert!(current > 7.0, "{current}");
}
