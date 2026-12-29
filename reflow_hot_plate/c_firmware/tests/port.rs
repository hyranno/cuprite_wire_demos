//! The port of the firmware to Rust (`firmware/`) against the original in C: both get the same bits from the two
//! converters, and must do the same with them. `closed_loop.rs` does it with
//! the circuit.

use embedded_hal::{
    pwm::{self, SetDutyCycle},
    spi::{self, Operation, SpiDevice},
};
use reflow_hot_plate_c_firmware as c;
use reflow_hot_plate_firmware::{self as port, AdcChannel, CONTROL_PERIOD, PWM_STEPS};
use std::{cell::Cell, convert::Infallible};

/// What the two converters send: the 16 bits of the MAX6675, and the code of the PT100.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sensors {
    thermocouple: u16,
    rtd: u16,
}

/// Bit 2 of the MAX6675.
const OPEN: u16 = 1 << 2;

impl Sensors {
    /// Ideal sensors, with the resistors of the control board.
    fn at(thermocouple: f64, rtd: f64) -> Self {
        let resistance = 100.0 * (1.0 + 3.9083e-3 * rtd - 5.775e-7 * rtd * rtd);
        let amplified = 6.0 * (resistance / (resistance + 1000.0) - 100.0 / 1100.0);
        Sensors {
            thermocouple: ((thermocouple * 4.0) as u16) << 3,
            rtd: (amplified * 4095.0).round() as u16,
        }
    }
}

struct Spi<'a>(&'a Cell<Sensors>);

impl spi::ErrorType for Spi<'_> {
    type Error = Infallible;
}

impl SpiDevice for Spi<'_> {
    fn transaction(&mut self, operations: &mut [Operation<'_, u8>]) -> Result<(), Infallible> {
        let [Operation::Read(data)] = operations else {
            panic!("the MAX6675 is only read");
        };
        data.copy_from_slice(&self.0.get().thermocouple.to_be_bytes());
        Ok(())
    }
}

struct Adc<'a>(&'a Cell<Sensors>);

impl AdcChannel for Adc<'_> {
    fn read(&mut self) -> f32 {
        self.0.get().rtd.into()
    }
}

struct Heater;

impl pwm::ErrorType for Heater {
    type Error = Infallible;
}

impl SetDutyCycle for Heater {
    fn max_duty_cycle(&self) -> u16 {
        PWM_STEPS
    }

    fn set_duty_cycle(&mut self, _: u16) -> Result<(), Infallible> {
        Ok(())
    }
}

/// Gives both the same sensors for `seconds` from the start of the profile on, and panics at the first difference.
/// `sensors` gets the time and the last duty cycle, from 0 to 1. Returns the state at the end.
fn compare(seconds: f64, mut sensors: impl FnMut(f64, f64) -> Sensors) -> port::State {
    let now = Cell::new(Sensors::at(25.0, 25.0));
    let original = c::Firmware::new();
    let mut ported = port::Firmware::new(Spi(&now), Adc(&now), Heater);
    original.hardware().thermocouple = now.get().thermocouple;
    original.set_adc(now.get().rtd);
    original.start();
    assert_eq!(original.control().state, c::State::Precheck);
    // The port has no menu. It starts here, but with the MAX6675 read as often as in C since the reset, so that both read
    // it at the same times from now on.
    let start = original.hardware().now;
    for time in 251..=start {
        ported.poll(time);
    }

    let mut duty = 0;
    for step in 0..(seconds * 1e3) as u32 / CONTROL_PERIOD {
        let time = f64::from(step * CONTROL_PERIOD) / 1e3;
        now.set(sensors(time, f64::from(duty) / f64::from(PWM_STEPS)));
        original.hardware().thermocouple = now.get().thermocouple;
        original.set_adc(now.get().rtd);

        let start = original.hardware().now;
        original.run(CONTROL_PERIOD);
        for time in start + 1..=start + CONTROL_PERIOD {
            ported.poll(time);
            if time.is_multiple_of(CONTROL_PERIOD) {
                duty = ported.control();
            }
        }

        let expected = (original.control(), original.hardware().duty);
        let state = match ported.control.state {
            port::State::Precheck => c::State::Precheck,
            port::State::Heating => c::State::Heating,
            port::State::Done => c::State::Done,
            port::State::Error => c::State::Error,
        };
        let control = c::Control {
            state,
            thermocouple: ported.thermocouple.into(),
            rtd: ported.rtd.into(),
            temperature: ported.control.temperature.into(),
            target: ported.control.target.into(),
        };
        assert_eq!(
            (control, u32::from(duty)),
            expected,
            "the port (left) and C at {time} s, with {:?}",
            now.get()
        );
    }
    ported.control.state
}

/// A plate that the duty cycle heats, without the lag of its sensors.
fn plate(ambient: f64) -> impl FnMut(f64) -> f64 {
    let mut temperature = ambient;
    move |duty| {
        temperature += (210.0 * duty - (temperature - ambient) / 3.0) / 40.0 * 0.1;
        temperature
    }
}

/// Every code of the two converters, also those that no temperature gives.
#[test]
fn the_conversions_are_the_same() {
    let original = c::Firmware::new();
    // `main` starts the display first.
    original.run(200);
    let mut different = vec![];
    for bits in 0..=u16::MAX {
        // The 12 bits of the other converter only have to be all of them once.
        let rtd = bits & 0xFFF;
        original.set_adc(rtd);
        original.hardware().thermocouple = bits;
        // Long enough for the next answer of the MAX6675, and a run of the control loop at the end.
        original.hardware().now += 299;
        original.step();
        let expected = original.control();
        let (thermocouple, rtd) = (
            port::thermocouple_temperature(bits),
            port::rtd_temperature(rtd.into()),
        );
        if (i32::from(thermocouple), i32::from(rtd)) != (expected.thermocouple, expected.rtd) {
            different.push((bits, thermocouple, rtd, expected));
        }
    }
    assert!(
        different.is_empty(),
        "{} differ, the first: {:?}",
        different.len(),
        different[0]
    );
}

#[test]
fn the_whole_profile_is_the_same() {
    for ambient in [12.0, 25.0, 40.0] {
        let mut plate = plate(ambient);
        let end = compare(380.0, |_, duty| {
            let temperature = plate(duty);
            Sensors::at(temperature + 5.0, temperature)
        });
        assert_eq!(end, port::State::Done, "from {ambient} °C");
    }
}

/// Faults that stop the firmware, and the same ones too short for it.
#[test]
fn the_faults_are_the_same() {
    type Fault = fn(Sensors) -> Sensors;
    let faults: [(&str, Fault); 7] = [
        ("open thermocouple", |s| Sensors {
            thermocouple: s.thermocouple | OPEN,
            ..s
        }),
        ("cold thermocouple", |s| Sensors {
            thermocouple: 25 << 5,
            ..s
        }),
        ("PT100 at 0 V", |s| Sensors { rtd: 0, ..s }),
        // More than 16 bits of hundredths of a degree.
        ("PT100 at 3.3 V", |s| Sensors { rtd: 4095, ..s }),
        ("thermocouple at its end", |s| Sensors {
            thermocouple: 0x7FF8,
            ..s
        }),
        ("too hot", |_| Sensors::at(280.0, 280.0)),
        ("too cold", |_| Sensors::at(8.0, 2.0)),
    ];
    for (name, fault) in faults {
        for (length, end) in [(0.5, port::State::Heating), (30.0, port::State::Error)] {
            let mut plate = plate(25.0);
            let state = compare(100.0, |time, duty| {
                let temperature = plate(duty);
                let sensors = Sensors::at(temperature + 5.0, temperature);
                if (60.0..60.0 + length).contains(&time) {
                    fault(sensors)
                } else {
                    sensors
                }
            });
            assert_eq!(state, end, "{name} for {length} s");
        }
    }
}

/// Any bits, each for up to 3 s: some within what the firmware accepts, and some not.
#[test]
fn random_sensors_are_the_same() {
    // A linear congruential generator, so that every run is the same.
    let mut state = 1u64;
    let mut random = move |below: u32| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 32) % u64::from(below)) as u32
    };
    let mut ends = vec![];
    for _ in 0..200 {
        let mut sensors = Sensors::at(25.0, 25.0);
        let mut until = 0.0;
        ends.push(compare(30.0, |time, _| {
            if time >= until {
                until = time + f64::from(1 + random(30)) / 10.0;
                sensors = if random(10) == 0 {
                    Sensors {
                        thermocouple: random(1 << 16) as u16,
                        rtd: random(1 << 12) as u16,
                    }
                } else {
                    let temperature = f64::from(random(2500)) / 10.0 + 10.0;
                    let apart = f64::from(random(280)) / 10.0 - 4.0;
                    Sensors::at((temperature + apart).max(0.0), temperature)
                };
            }
            sensors
        }));
    }
    for state in [port::State::Heating, port::State::Error] {
        assert!(ends.contains(&state), "no run ended in {state:?}");
    }
}
