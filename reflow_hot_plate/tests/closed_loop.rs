//! The whole loop: the firmware switches the heater, the plate gets hot, and the firmware reads its sensors.
//!
//! The switch of the heater and the circuit of the PT100 are those of the control board. The firmware is a port of the
//! original (`firmware/`) that runs together with ngspice, on the pins that `cuprite_wire_embedded_hal` gives it. **The thermal values of the plate are assumed**
//! ([`Plate`]): the original has none, and nobody has measured them. What depends on them is said at the tests.
//!
//! Simplified: the supply holds its 24 V, the plate has the same temperature everywhere, the average of 100 samples
//! of the converter is one sample, as nothing here makes noise, and the lines of the SPI bus are not in the circuit: the
//! MAX6675 gets whole transactions.

mod common;

use std::{cell::RefCell, rc::Rc};

use common::{ground, name, source, to_spice, without_warnings};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, SpiceNetlist,
        analysis::Tran,
        cosim::{DeviceIo, DeviceModels, DevicePins},
        devices::Behavioral,
        digital::{InputCharacteristics, OutputCharacteristics},
        measure::Signal,
        variation::Parameter,
    },
};
use cuprite_wire_embedded_hal::{AdcPin, Board, SpiChip, full_duplex};
use embedded_hal::spi::Operation;
use reflow_hot_plate::control_board::{heater_driver::HeaterDriver, temperature::Pt100};
use reflow_hot_plate_firmware::{
    ADC_BITS, ADC_REFERENCE, AdcChannel, CONTROL_PERIOD, Control, Firmware, PROFILE, PWM_PERIOD,
    PWM_STEPS, SENSOR_OPEN, State,
};

const AMBIENT: f64 = 25.0;

/// The heat of the plate. Only the resistance of the heater is from the original.
#[derive(Clone, Copy)]
struct Plate {
    /// J/K. The aluminium of 80 mm x 80 mm x 1.6 mm alone has about 24 J/K.
    capacity: f64,
    /// K/W, to the air.
    resistance: f64,
    /// Seconds that each sensor is behind the plate.
    lag: f64,
}

/// With a small board on it.
const PLATE: Plate = Plate {
    capacity: 40.0,
    resistance: 3.0,
    lag: 3.0,
};

/// What breaks, at [`Bench::fault_at`].
#[derive(Clone, Copy, PartialEq)]
enum Fault {
    None,
    /// Wire 1 of the PT100, which puts the amplifier to its upper end.
    Rtd,
    /// The converter notices it.
    ThermocoupleOpen,
    /// The thermocouple comes off the plate and cools down.
    ThermocoupleLoose,
    /// The MOSFET conducts, whatever its gate gets.
    MosfetShort,
}

#[derive(Clone, Copy)]
struct Bench {
    plate: Plate,
    fault: Fault,
    fault_at: f64,
    /// The resistors of the bridge, of 1 %: above the sensor, and the top and the bottom one of the other side.
    bridge: [f64; 3],
}

const BENCH: Bench = Bench {
    plate: PLATE,
    fault: Fault::None,
    fault_at: 0.0,
    bridge: [1000.0, 1000.0, 100.0],
};

/// The pins of the microcontroller that are in the circuit.
#[derive(DevicePins)]
struct Mcu {
    pt100: InputCharacteristics,
    heater: OutputCharacteristics,
}

/// The MAX6675.
#[derive(DevicePins)]
struct Converter {
    /// 1 V is 1 °C at the thermocouple.
    thermocouple: InputCharacteristics,
}

struct Max6675 {
    /// It starts a conversion when it has been read, so a value is as old as the one before.
    conversion: u16,
    opens_at: f64,
}

impl Max6675 {
    /// 12 bits of 0.25 °C from bit 3 on, and bit 2 for an open thermocouple.
    fn convert(&mut self, io: &DeviceIo<'_>) {
        let quarters = (io.voltage(Converter::THERMOCOUPLE) * 4.0).clamp(0.0, 4095.0) as u16;
        let open = io.time() >= self.opens_at;
        self.conversion = (quarters << 3) | (u16::from(open) << 2);
    }
}

impl SpiChip for Max6675 {
    fn step(&mut self, io: &mut DeviceIo<'_>) {
        if io.is_first_point() {
            self.convert(io);
        }
    }

    fn transaction(&mut self, io: &mut DeviceIo<'_>, operations: &mut [Operation<'_, u8>]) {
        full_duplex(operations, 0x00, |_, miso| {
            for (byte, answer) in miso.iter_mut().zip(self.conversion.to_be_bytes()) {
                *byte = answer;
            }
        });
        self.convert(io);
    }
}

/// The converter in the microcontroller. One sample is the average of all.
struct Pt100Adc(AdcPin);

impl AdcChannel for Pt100Adc {
    fn read(&mut self) -> f32 {
        f32::from(cuprite_wire_embedded_hal::AdcChannel::read(&mut self.0))
    }
}

/// The period at which the main loop of the firmware runs here, in seconds. The real one is faster, but each run makes
/// ngspice take small steps, so it is that of the PWM, which does the same. The MAX6675 is read every 260 ms, not 251 ms.
const LOOP_PERIOD: f64 = PWM_PERIOD;

/// A run of the control loop, ten times a second.
#[derive(Debug, Clone, Copy)]
struct Step {
    time: f64,
    /// In °C, as the firmware has them.
    rtd: f64,
    thermocouple: f64,
    shown: f64,
    target: f64,
    duty: f64,
    state: State,
}

impl Bench {
    fn netlist(&self) -> SpiceNetlist {
        let mut c = CircuitBuilder::new();
        let driver = c.instantiate_subcircuit(Named("heater", HeaterDriver));
        let pt100 = c.instantiate_subcircuit(Named("pt100", Pt100));
        let gnd = driver.gnd;
        ground(&mut c, gnd);
        c.connect(pt100.gnd, gnd);
        let v24 = IndependentSource::voltage(24.0);
        source(&mut c, "v24", v24, driver.v24, gnd);
        let v3v3 = IndependentSource::voltage(3.3);
        source(&mut c, "v3v3", v3v3, pt100.v3v3, gnd);

        let mcu = Mcu {
            pt100: InputCharacteristics::cmos(3.3),
            heater: OutputCharacteristics::cmos(3.3).with_edges(1e-6, 1e-6),
        };
        let mcu = c.instantiate_part(Named("mcu", mcu.device("mcu")));
        c.connect(mcu.gnd, gnd);
        c.connect(mcu.heater, driver.control);
        c.connect(mcu.pt100, pt100.out);

        let converter = Converter {
            thermocouple: InputCharacteristics::cmos(3.3),
        };
        let converter = c.instantiate_part(Named("max6675", converter.device("max6675")));
        c.connect(converter.gnd, gnd);

        let plate = c.instantiate_part(Named("plate", self.heat()));
        for (pin, node) in [
            ("supply", driver.heater[0]),
            ("switched", driver.heater[1]),
            ("rtd1", pt100.wires[0]),
            ("rtd2", pt100.wires[1]),
            ("rtd3", pt100.wires[2]),
            ("thermocouple", converter.thermocouple),
            ("ref", gnd),
        ] {
            c.connect(plate[pin], node);
        }
        name(&mut c, plate["temperature"], "PLATE");

        let resistors = ["r_bridge_sensor", "r_bridge_top", "r_bridge_bottom"];
        resistors
            .into_iter()
            .zip(self.bridge)
            .fold(to_spice(c), |netlist, (resistor, ohms)| {
                let part = format!("/pt100/{resistor}");
                netlist.with_changed(&part, Parameter::Value, ohms).unwrap()
            })
    }

    /// The heater, the plate and its two sensors. The temperatures are voltages, 1 V for 1 °C, and heat is a current.
    fn heat(&self) -> Behavioral {
        let Plate {
            capacity,
            resistance,
            lag,
        } = self.plate;
        // 2.74 Ω cold and 4.81 Ω at 200 °C more, by the notes of the author.
        let heater = format!("(2.74*(1 + 3.777e-3*(V(temperature,ref) - {AMBIENT})))");
        let fault = |fault| if self.fault == fault { 1.0 } else { 0.0 };
        let at = self.fault_at;
        let pulse = |fault_is| format!("PULSE(0 {} {at} 1m 1m 1e6)", fault(fault_is));
        let sensor = "(100*(1 + 3.9083e-3*V(rtd,ref) - 5.775e-7*V(rtd,ref)*V(rtd,ref)))";
        Behavioral::new(
            [
                "supply",
                "switched",
                "rtd1",
                "rtd2",
                "rtd3",
                "thermocouple",
                "temperature",
                "ref",
            ],
            [
                format!("Bheater supply switched I = V(supply,switched)/{heater}"),
                format!("Bheat ref temperature I = V(supply,switched)*V(supply,switched)/{heater}"),
                format!("Cplate temperature ref {capacity}"),
                format!("Rair temperature air {resistance}"),
                format!("Vair air ref {AMBIENT}"),
                // The sensors take next to no heat from the plate.
                format!("Rrtd temperature rtd {}", 1e3 * lag),
                "Crtd rtd ref 1m".into(),
                format!("Bsensor hot rtd2 I = V(hot,rtd2)/{sensor}"),
                "Rwire3 rtd2 rtd3 1m".into(),
                format!("Vrtd rtd_open ref {}", pulse(Fault::Rtd)),
                "Swire1 rtd1 hot rtd_open ref closed".into(),
                format!("Vloose loose ref {}", pulse(Fault::ThermocoupleLoose)),
                "Stouch temperature touch loose ref closed".into(),
                format!("Rthermocouple touch thermocouple {}", 1e3 * lag),
                "Cthermocouple thermocouple ref 1m".into(),
                "Sloose air thermocouple loose ref cooling".into(),
                format!("Vshort short ref {}", pulse(Fault::MosfetShort)),
                "Sshort switched ref short ref shorted".into(),
                ".model closed SW(VT=0.5 VH=0 RON=1e9 ROFF=1m)".into(),
                format!(".model cooling SW(VT=0.5 VH=0 RON={} ROFF=1e12)", 1e4 * lag),
                ".model shorted SW(VT=0.5 VH=0 RON=10m ROFF=1e9)".into(),
            ],
        )
    }
}

struct Run {
    steps: Vec<Step>,
    /// The temperature of the plate, in °C.
    plate: Signal,
}

fn simulate(bench: &Bench, seconds: f64) -> Run {
    let deck = bench.netlist().deck();
    let plate = deck.voltage("/PLATE").unwrap();
    let tran = Tran::new(10e-3, seconds).probe(&plate);

    let board = Board::new();
    let open = bench.fault == Fault::ThermocoupleOpen;
    let converter = Max6675 {
        conversion: 0,
        opens_at: if open { bench.fault_at } else { f64::INFINITY },
    };
    // 72 MHz / 256
    let spi = board.spi_device("max6675", 281.25e3, converter);
    let adc = Pt100Adc(board.adc(Mcu::PT100, ADC_BITS, ADC_REFERENCE));
    let heater = board.pwm(Mcu::HEATER, PWM_PERIOD, PWM_STEPS);

    let steps = Rc::new(RefCell::new(vec![]));
    let (clock, log) = (board.clone(), steps.clone());
    let mut firmware = cuprite_wire_embedded_hal::Firmware::new(
        &board,
        LOOP_PERIOD,
        move || Firmware::new(spi, adc, heater),
        move |firmware| {
            let now = (clock.time() * 1e3).round() as u32;
            firmware.poll(now);
            if !now.is_multiple_of(CONTROL_PERIOD) {
                return;
            }
            let duty = firmware.control();
            let celsius = |hundredths: i16| f64::from(hundredths) / 100.0;
            log.borrow_mut().push(Step {
                time: clock.time(),
                rtd: celsius(firmware.rtd),
                thermocouple: celsius(firmware.thermocouple),
                shown: celsius(firmware.control.temperature),
                target: f64::from(firmware.control.target),
                duty: f64::from(duty) / f64::from(PWM_STEPS),
                state: firmware.control.state,
            });
        },
    );
    let models = DeviceModels::new().with_peers("mcu", &board.peer_devices(), &mut firmware);
    let simulation = deck.analysis(&tran).run_with(models).unwrap();
    let result = without_warnings(simulation).unwrap().result(&tran).unwrap();
    Run {
        steps: steps.take(),
        plate: result.signal(&plate).unwrap(),
    }
}

impl Run {
    fn plate_at(&self, time: f64) -> f64 {
        self.plate.value_at(time).unwrap()
    }

    /// The first step in this state.
    fn first(&self, state: State) -> Option<Step> {
        self.steps.iter().find(|step| step.state == state).copied()
    }

    fn between(&self, from: f64, to: f64) -> impl Iterator<Item = &Step> {
        self.steps
            .iter()
            .filter(move |step| (from..to).contains(&step.time))
    }
}

/// The lowest and the highest value.
fn range(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::MAX, f64::MIN), |(low, high), value| {
        (low.min(value), high.max(value))
    })
}

/// Until here the profile rises or stays (237 °C at the end). From 10 s on, as the plate has to warm up its sensors first.
const RISE: (f64, f64) = (10.0, 200.0);

/// The error of what the firmware shows, and of the plate, while the profile rises.
fn errors(run: &Run) -> [(f64, f64); 2] {
    let rise = || run.between(RISE.0, RISE.1);
    let shown = range(rise().map(|step| step.shown - step.target));
    let plate = range(rise().map(|step| run.plate_at(step.time) - step.target));
    println!(
        "shown {:+.1} to {:+.1} °C, plate {:+.1} to {:+.1} °C",
        shown.0, shown.1, plate.0, plate.1
    );
    [shown, plate]
}

/// What the firmware shows stays within ±5 °C of the profile while this rises. The plate itself does not, as the PT100 of
/// this board is right and the firmware adds 5 °C to it. The way down is not controlled: the plate has no fan.
#[test]
fn profile() {
    let run = simulate(&BENCH, 361.0);
    for time in (0..=360).step_by(20).map(f64::from) {
        let step = run.between(time, time + 0.15).last().unwrap();
        println!(
            "{time:5.0} s: target {:3.0}, shown {:5.1}, plate {:5.1} °C, duty {:3.0} %",
            step.target,
            step.shown,
            run.plate_at(step.time),
            100.0 * step.duty,
        );
    }
    let [shown, plate] = errors(&run);
    assert!(shown.0 > -5.0 && shown.1 < 5.0, "{shown:?}");
    assert!(plate.0 < -5.0, "{plate:?}");

    let steps = || run.between(RISE.0, RISE.1);
    let count = steps().count() as f64;
    let average = steps()
        .map(|step| run.plate_at(step.time) - step.target)
        .sum::<f64>()
        / count;
    let share = |test: fn(f64) -> bool| {
        100.0 * steps().filter(|step| test(step.duty)).count() as f64 / count
    };
    let (off, full) = (share(|duty| duty == 0.0), share(|duty| duty == 1.0));
    println!("plate {average:+.1} °C on average; heater off {off:.0} %, full {full:.0} %");
    assert!((-5.0..0.0).contains(&average), "{average}");
    // The controller mostly switches between off and full.
    assert!(off + full > 50.0, "{off} {full}");

    let peak = run.plate.max();
    println!("peak {:.1} °C at {:.0} s", peak.value, peak.at);
    assert!((230.0..240.0).contains(&peak.value), "{peak:?}");

    // It is done after the 360 s of the profile, however hot the plate still is.
    assert!(run.first(State::Error).is_none());
    let done = run.first(State::Done).unwrap();
    let hot = run.plate_at(done.time);
    println!("done at {:.1} s with {hot:.0} °C", done.time);
    assert!((done.time - PROFILE.len() as f64).abs() < 0.5, "{done:?}");
    assert!(hot > 60.0, "{hot}");
}

/// The heater of 120 W is too weak for a plate with half more to heat than assumed.
#[test]
fn heavy_plate() {
    let plate = Plate {
        capacity: 60.0,
        ..PLATE
    };
    let run = simulate(&Bench { plate, ..BENCH }, RISE.1);
    let [shown, _] = errors(&run);
    assert!(shown.0 < -5.0, "{shown:?}");
    // Behind, although the heater is full on.
    let last = |step: &&Step| step.target - step.shown > 5.0 && step.time > 100.0;
    let duty = range(run.steps.iter().filter(last).map(|step| step.duty));
    assert_eq!(duty, (1.0, 1.0));
}

/// Sensors slower than assumed let the plate get hotter than the profile at the start.
#[test]
fn slow_sensors() {
    let plate = Plate { lag: 6.0, ..PLATE };
    let run = simulate(&Bench { plate, ..BENCH }, RISE.1);
    let [shown, plate] = errors(&run);
    assert!(shown.0 > -6.0 && shown.1 < 6.0, "{shown:?}");
    assert!(plate.1 > 10.0, "{plate:?}");
}

/// Until the firmware stops, and how. `None`: it does not.
fn stop(bench: &Bench, seconds: f64) -> (Run, Option<Step>) {
    let run = simulate(bench, seconds);
    let error = run.first(State::Error);
    match error {
        Some(step) => println!(
            "stops at {:.1} s: PT100 {:.1}, thermocouple {:.1}, plate {:.1} °C",
            step.time,
            step.rtd,
            step.thermocouple,
            run.plate_at(step.time)
        ),
        None => println!("does not stop"),
    }
    if let Some(step) = error {
        assert!(run.between(step.time, seconds).all(|s| s.duty == 0.0));
    }
    (run, error)
}

const FAULT_AT: f64 = 20.0;

fn with_fault(fault: Fault) -> Bench {
    Bench {
        fault,
        fault_at: FAULT_AT,
        ..BENCH
    }
}

/// More than 10 wrong readings in a row stop it, so a broken thermocouple does within 2 s.
#[test]
fn thermocouple_faults() {
    let (_, error) = stop(&with_fault(Fault::ThermocoupleOpen), 25.0);
    let after = error.unwrap().time - FAULT_AT;
    assert!(after > 1.0 && after < 2.0, "{after}");

    // It is noticed by the difference of the two sensors.
    let (run, error) = stop(&with_fault(Fault::ThermocoupleLoose), 45.0);
    let error = error.unwrap();
    assert!(error.time - FAULT_AT < 15.0, "{error:?}");
    assert!(error.rtd - error.thermocouple > 20.0);
    assert!(run.plate.final_value() < run.plate_at(error.time));
}

/// With wire 1 of the PT100 broken the firmware reads some 40 °C, and not an open sensor. It takes the thermocouple then,
/// as this is higher, and stops when the two are 20 °C apart.
#[test]
fn rtd_fault() {
    let early = Bench {
        fault_at: 8.0,
        ..with_fault(Fault::Rtd)
    };
    let (run, error) = stop(&early, 40.0);
    let error = error.unwrap();
    println!("{:.1} s after the break", error.time - early.fault_at);
    assert!((30.0..60.0).contains(&error.rtd), "{error:?}");
    assert!(error.thermocouple - error.rtd > 20.0);
    assert!(error.time - early.fault_at > 2.0);
    assert!(run.plate.max().value < 120.0);
}

/// The firmware has nothing but Q2 to switch the heater off. If it fails as a short circuit, the firmware notices that the
/// plate gets too hot, and can do nothing about it.
#[test]
fn shorted_mosfet() {
    let (run, error) = stop(&with_fault(Fault::MosfetShort), 250.0);
    let error = error.unwrap();
    assert!(error.shown > 270.0, "{error:?}");
    let end = run.plate.final_value();
    println!("{end:.0} °C at the end");
    assert!(end > run.plate_at(error.time) + 5.0);
}

/// Three resistors of the bridge at their limits of 1 %, each in the direction that makes the PT100 read more. The two
/// offsets of the firmware put it 10 °C over the thermocouple already, so 10 °C more stop a board without a fault.
#[test]
fn board_with_large_errors() {
    let bench = Bench {
        bridge: [990.0, 1010.0, 99.0],
        ..BENCH
    };
    let (_, error) = stop(&bench, 205.0);
    let error = error.unwrap();
    assert!(error.time > 100.0, "{error:?}");
    assert!(error.rtd - error.thermocouple > 20.0);
}

/// The limits of the firmware, without the circuit.
#[test]
fn limits_of_the_firmware() {
    let ticks_until_error = |thermocouple, rtd| {
        let mut control = Control::default();
        (1..=100).find(|_| {
            control.tick(thermocouple, rtd);
            control.state == State::Error
        })
    };
    // In hundredths of a degree.
    for (thermocouple, rtd) in [
        (2_000, 27_001),      // too different and too hot
        (26_000, 27_001),     // too hot
        (500, 999),           // too cold
        (2_500, 4_501),       // too different
        (SENSOR_OPEN, 1_500), // an open thermocouple
        (1_500, SENSOR_OPEN), // an open PT100
    ] {
        let ticks = ticks_until_error(thermocouple, rtd);
        assert_eq!(ticks, Some(11), "{thermocouple} {rtd}");
    }
    for (thermocouple, rtd) in [(26_000, 27_000), (500, 1_000), (2_500, 4_500)] {
        let ticks = ticks_until_error(thermocouple, rtd);
        assert_eq!(ticks, None, "{thermocouple} {rtd}");
    }

    // It does not start on a plate of 55 °C or more.
    let mut control = Control::default();
    control.tick(5_000, 5_500);
    assert_eq!(control.state, State::Precheck);
    control.tick(5_000, 5_499);
    assert_eq!(control.state, State::Heating);
}
