//! The original firmware wakes up, measures, sends and sleeps again, on the whole board.
//!
//! The circuit is that of the board, with the microcontroller and the temperature sensor as devices with the currents of their datasheets. The
//! firmware decides what is on, and when. The results are compared with the three pictures of the author (Power Profiler Kit II).
//!
//! Assumed: the cell, the electrode and the light (see [`Wake`]), and the values marked so in `src/lib.rs`.
//!
//! These tests need the firmware (`build.py`): `PARASITE_FIRMWARE=<directory> cargo test -p b_parasite_firmware -- --ignored`

use b_parasite_firmware::{Call, Cpu, Peripheral, Radio, Shtc3Pins, Soc, SocPins, amps};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    spice::{
        Ammeter, IndependentSource, SpiceOptions,
        analysis::Tran,
        cosim::{DeviceModels, DevicePins},
        devices::Behavioral,
        measure::Signal,
        options::SimOptions,
        power::{PowerBudget, PowerReport, battery_life_hours},
        variation::Parameter,
    },
};
use cuprite_wire_embedded_hal::AsyncFirmware;
use std::{env, path::PathBuf};

/// A new cell. Inside it has 10 Ω to 15 Ω until it is half empty (TI SWRA349, figure 6).
const VOLTS: f64 = 3.0;
const CELL_OHMS: f64 = 15.0;
/// As in `b_parasite/tests`: a typical pin, and the electrode with a quarter of the capacitance that water adds, which shows as 63 %.
const PIN_OHMS: f64 = 200.0;
const ELECTRODE: f64 = 28.5e-12 + 0.25 * (466e-12 - 28.5e-12);
/// 1000 lx of white light, which the firmware shows as 420 lx.
const LIGHT_AMPS: f64 = 0.15e-6 * 1000.0;

/// The author (`code/samples/ble/media/power-profile/`): the sleep; the average while it advertises every 30 ms; and the charge of
/// a whole wake-up when it does every 100 ms.
const AUTHOR_SLEEP: f64 = 3.09e-6;
const AUTHOR_ADVERTISING: f64 = 806.69e-6;
const AUTHOR_WAKE: f64 = 369.87e-6;
/// The current during the PWM, read from the same picture.
const AUTHOR_PWM: f64 = 3.0e-3;

/// The sleep of the firmware for the board. Here it is 2 s.
const SLEEP: f64 = 600.0;
/// The capacity that the author calculates with, in Ah.
const CAPACITY: f64 = 0.2;
const HOURS_PER_YEAR: f64 = 8766.0;

/// The cell, the temperature sensor and the module are devices or sources of the test instead. The others take no current: the firmware does not
/// use the LED after its start, nobody presses the buttons, and the current of the crystal is in that of the chip.
const WITHOUT_MODEL: [&str; 7] = [
    "/battery",
    "/climate/sensor",
    "/mcu/button",
    "/mcu/crystal",
    "/mcu/led",
    "/mcu/module",
    "/mcu/reset",
];

/// One wake-up, and a part of the sleep after it.
struct Wake {
    awake: PowerReport,
    asleep: PowerReport,
    /// How long it is awake.
    seconds: f64,
    /// Charges into the microcontroller while it is awake, by what takes them.
    charges: Vec<(String, f64)>,
    /// From the beginning of the first advertisement to that of the last one.
    advertising: f64,
    /// The data of the advertisement.
    data: Vec<u8>,
    lowest: f64,
    highest_current: f64,
}

fn firmware(interval: u32) -> PathBuf {
    let directory =
        env::var("PARASITE_FIRMWARE").expect("PARASITE_FIRMWARE is the directory of build.py");
    PathBuf::from(directory).join(format!("build-{interval}/zephyr/zephyr.exe"))
}

#[track_caller]
fn two_pins(c: &mut CircuitBuilder, name: &str, line: String, p: Node, n: Node) {
    let part = c.instantiate_part(Named(name, Behavioral::new(["p", "n"], [line])));
    c.connect(part["p"], p);
    c.connect(part["n"], n);
}

/// The board from its start until it sleeps for 1.5 s.
fn wake(interval: u32) -> Wake {
    let (mut c, board) = b_parasite::circuit();
    let (v3, gnd) = (board.mcu.v3, board.mcu.gnd);
    let cell = c.instantiate_part(Named("cell", IndependentSource::voltage(VOLTS)));
    c.connect(cell.n, gnd);
    two_pins(&mut c, "inner", format!("R1 p n {CELL_OHMS}"), cell.p, v3);
    let electrode = format!("C1 p n {ELECTRODE}");
    two_pins(&mut c, "electrode", electrode, board.electrode, gnd);
    let soc = SocPins::new(VOLTS, PIN_OHMS).device("soc");
    let soc = c.instantiate_part(Named("soc", soc));
    let meter = c.instantiate_part(Named("meter", Ammeter));
    let shtc3 = c.instantiate_part(Named("shtc3", Shtc3Pins::default().device("shtc3")));
    for (pin, node) in [
        (meter.p, v3),
        (meter.n, soc.vdd),
        (soc.gnd, gnd),
        (soc.pwm, board.mcu.soil.pwm),
        (soc.soil_level, board.mcu.soil.level),
        (soc.light_supply, board.mcu.light.supply),
        (soc.light_level, board.mcu.light.level),
        (shtc3.vdd, v3),
        (shtc3.gnd, gnd),
    ] {
        c.connect(pin, node);
    }

    let options = SpiceOptions::new().exclude_unsupported().measure_power();
    let netlist = c.build(&()).to_netlist().unwrap();
    let netlist = netlist.to_spice_with(&options).unwrap();
    let excluded: Vec<&str> = (netlist.excluded().iter())
        .map(|part| part.instance.as_str())
        .collect();
    assert_eq!(excluded, WITHOUT_MODEL);
    let light = Parameter::Named("amps".into());
    let netlist = netlist
        .with_changed("/light/sensor", light, LIGHT_AMPS)
        .unwrap();
    // Nothing sets the voltage at the crystal. 1 TΩ at each node takes 3 pA.
    let deck = netlist.deck().options(SimOptions::new().rshunt(1e12));
    let budget = PowerBudget::new(deck.netlist()).unwrap();
    let into_soc = deck.current(&meter).unwrap();
    let from_cell = deck.current(&cell).unwrap();
    let supply = deck.voltage(v3).unwrap();
    let probes = [into_soc.clone(), from_cell.clone(), supply.clone()];
    // The LED flashes for 0.8 s, then it is awake for 1.1 s and sleeps for 2 s.
    let tran = Tran::new(1e-3, 3.5)
        .with_max_step(5e-3)
        .probes(budget.probes().chain(probes));

    let pins = Soc::new("shtc3");
    let (soc, program) = (pins.clone(), firmware(interval));
    let mut firmware = AsyncFirmware::new(&pins.board, move || soc.clone().run(program.clone()));
    let peers = pins.board.peer_devices();
    let peers: Vec<&str> = peers.iter().map(String::as_str).collect();
    let models = DeviceModels::new().with_peers("soc", &peers, &mut firmware);
    let simulation = deck.analysis(&tran).run_with(models).unwrap();
    assert!(
        simulation.warnings().is_empty(),
        "{:?}",
        simulation.warnings()
    );
    let result = simulation.result(&tran).unwrap();

    let log = pins.log.borrow();
    let request = |call| log.iter().find(|request| request.call == call).unwrap();
    let start = request(Call::Adc).time;
    let end = request(Call::AdvertisingStops).time + 1e-3;
    let signal = |probe| -> Signal { result.signal(probe).unwrap() };
    let into_soc = signal(&into_soc).window(start..end).unwrap();
    // The modes of the three logs overlap, so this takes the charge that each mode adds. The rest is the current of the pins.
    let (cpu, radio, peripheral) = (pins.cpu.log(), pins.radio.log(), pins.peripheral.log());
    let (by_cpu, by_radio, by_peripheral) = (
        cpu.charge_by_mode(&into_soc).unwrap(),
        radio.charge_by_mode(&into_soc).unwrap(),
        peripheral.charge_by_mode(&into_soc).unwrap(),
    );
    let mut charges = Vec::new();
    for mode in [Cpu::Works, Cpu::Sleeps] {
        let charge = by_cpu.get(&mode).unwrap().own_charge;
        charges.push((format!("CPU {mode:?}"), charge));
    }
    for mode in [Radio::Prepares, Radio::RampsUp, Radio::Sends] {
        let charge = by_radio.get(&mode).unwrap().own_charge;
        charges.push((format!("radio {mode:?}"), charge));
    }
    for mode in [Peripheral::Pwm, Peripheral::I2c] {
        let charge = by_peripheral.get(&mode).unwrap().own_charge;
        charges.push((format!("peripheral {mode:?}"), charge));
    }
    let known: f64 = charges.iter().map(|(_, charge)| charge).sum();
    charges.push(("pins".into(), by_cpu.total() - known));

    let events: Vec<f64> = (radio.entries().iter())
        .filter(|(_, mode)| *mode == Radio::Prepares)
        .map(|&(time, _)| time)
        .collect();
    let (first, last) = (events[0], events[events.len() - 1]);
    println!(
        "{} advertisements, {} requests of the firmware",
        events.len(),
        log.len()
    );
    let from_cell = signal(&from_cell);
    let report = |range| {
        let budget = budget.clone().window(range).tolerance(0.2);
        budget.report(&result).unwrap()
    };
    Wake {
        awake: report(start..end),
        asleep: report(end + 0.3..3.4),
        seconds: end - start,
        charges,
        advertising: from_cell.window(first..last).unwrap().average().abs(),
        data: request(Call::AdvertisingStarts).data.clone(),
        lowest: signal(&supply).min().value,
        highest_current: into_soc.max().value,
    }
}

impl Wake {
    fn charge(&self) -> f64 {
        self.awake.supply("/cell").unwrap().charge
    }

    fn sleep(&self) -> f64 {
        self.asleep.supply("/cell").unwrap().average_current
    }

    /// The average current with the sleep of the board.
    fn average(&self, sleep: f64) -> f64 {
        let supply = self.awake.supply("/cell").unwrap();
        supply.average_current_every(SLEEP + self.seconds, sleep)
    }

    fn print(&self) {
        println!(
            "awake for {:.3} s: {:.0} µC, up to {:.1} mA, at least {:.2} V",
            self.seconds,
            self.charge() * 1e6,
            self.highest_current * 1e3,
            self.lowest
        );
        for (name, charge) in &self.charges {
            println!("  {name}: {:.1} µC", charge * 1e6);
        }
        println!("{}\n{}", self.awake, self.asleep);
        println!("advertising: {:.1} µA", self.advertising * 1e6);
        println!("asleep: {:.3} µA", self.sleep() * 1e6);
    }
}

fn assert_close(what: &str, value: f64, expected: f64, tolerance: f64) {
    assert!(
        (value - expected).abs() <= tolerance,
        "{what}: {value:e}, expected {expected:e} ± {tolerance:e}"
    );
}

/// The default settings: what it sends, where the charge goes, and how long a cell lasts.
#[test]
#[ignore = "needs the firmware: see README.md"]
fn every_30_ms() {
    let wake = wake(30);
    wake.print();

    // BTHome: the flags, then the header of the service data, and before each value a byte that tells which one it is.
    let data = &wake.data[3..];
    assert_eq!(data[..5], [20, 0x16, 0xd2, 0xfc, 0x40]);
    assert_eq!(
        [7, 10, 14, 17, 19].map(|at| data[at]),
        [0x02, 0x05, 0x0c, 0x2e, 0x2f]
    );
    let number = |at: usize, size: usize| {
        let bytes = data[at..at + size].iter().rev();
        bytes.fold(0, |sum, byte| sum << 8 | u32::from(*byte)) as f64
    };
    let (celsius, lux) = (number(8, 2) / 100.0, number(11, 3) / 100.0);
    let (volts, humidity, moisture) = (number(15, 2) / 1000.0, number(18, 1), number(20, 1));
    println!("sends {celsius} °C, {humidity} %, {lux} lx, {volts} V, moisture {moisture} %");
    assert_close("temperature", celsius, 25.0, 0.02);
    assert_close("humidity", humidity, 50.0, 0.0);
    assert_close("voltage", volts, VOLTS, 0.015);
    // What the circuit alone gives in `b_parasite/tests`. One step of the ADC is 21 lx.
    assert_close("light", lux, 420.0, 25.0);
    assert_close("moisture", moisture, 63.0, 2.0);

    let sleep = wake.sleep();
    // From the datasheets only.
    assert_close("sleep", sleep, AUTHOR_SLEEP, 0.15e-6);
    // `EVENT_CPU` was fitted to this.
    assert_close("advertising", wake.advertising, AUTHOR_ADVERTISING, 5e-6);

    for (what, sleep) in [
        ("sleep of the datasheets", sleep),
        ("3.6 µA, as the author measured later", 3.6e-6),
    ] {
        let average = wake.average(sleep);
        let years = battery_life_hours(CAPACITY, average) / HOURS_PER_YEAR;
        let share = sleep * SLEEP / (average * (SLEEP + wake.seconds));
        println!(
            "{what}: {:.2} µA on average, {:.0} % of it asleep, {years:.1} years with 200 mAh, {:.1} with 126 mAh",
            average * 1e6,
            share * 100.0,
            years * 126.0 / 200.0
        );
    }
}

/// The other interval that the author measured, which nothing was fitted to.
#[test]
#[ignore = "needs the firmware: see README.md"]
fn every_100_ms() {
    let wake = wake(100);
    wake.print();
    let charge = wake.charge();
    // The picture of the author shows more current during the PWM than a timer takes, which the datasheet does not tell.
    let pwm = wake
        .charges
        .iter()
        .find(|(name, _)| name == "peripheral Pwm");
    let seconds = pwm.unwrap().1 / amps::PWM;
    let more = (AUTHOR_PWM - amps::PWM) * seconds;
    println!(
        "author: {:.0} µC; here {:.0} µC, and {:.0} µC with 3 mA during the PWM",
        AUTHOR_WAKE * 1e6,
        charge * 1e6,
        (charge + more) * 1e6
    );
    assert_close("charge of a wake-up", charge, 320e-6, 6e-6);
    // The datasheets explain all but a seventh of it, and with that current of the PWM it is a little more than measured.
    assert!(charge < AUTHOR_WAKE && AUTHOR_WAKE < charge + more);
}
