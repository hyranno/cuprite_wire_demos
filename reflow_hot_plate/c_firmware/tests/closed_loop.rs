//! The original firmware in C together with the circuit: it switches the heater, the plate gets hot, and it reads its
//! sensors. The bench is that of the port (`bench/src/lib.rs`), and only [`Original`] is between it and the C code.
//!
//! The port runs along. It gets what C reads, does not reach the heater, and must do the same at each run of the control
//! loop. So what `reflow_hot_plate/tests/closed_loop.rs` finds with the port is true for the C code too.

use cuprite_wire::spice::{analysis::Tran, measure::Signal};
use cuprite_wire_embedded_hal::{AdcChannel as _, AdcPin};
use embedded_hal::{
    pwm::{self, SetDutyCycle},
    spi::{self, Operation, SpiDevice},
};
use reflow_hot_plate_bench::{
    BENCH, Bench, Fault, Hardware, PANEL, Step, common::without_warnings, with_controller,
};
use reflow_hot_plate_c_firmware::{Button, Firmware, State};
use reflow_hot_plate_firmware::{self as port, CONTROL_PERIOD, PWM_STEPS};
use std::{cell::Cell, convert::Infallible, rc::Rc};

/// The C code on the hardware of the bench.
struct Original {
    firmware: Firmware,
    hardware: Hardware,
    /// What the MAX6675 sent, until the port has taken it.
    received: Rc<Cell<Option<u16>>>,
}

impl Original {
    /// Milliseconds from the reset to the start of the simulation. The port asks the MAX6675 at its start, and C does so
    /// every 260 ms here.
    const START: u32 = 2600;

    /// Someone chooses the profile `TS991AX35T4` in the menu, and starts it. The simulation begins only after that: until
    /// then the heater is off, and the sensors stay as they are.
    fn start(hardware: Hardware, received: Rc<Cell<Option<u16>>>) -> Self {
        let mut original = Original {
            firmware: Firmware::new(),
            hardware,
            received,
        };
        for now in (10..Self::START).step_by(10) {
            original.poll(now);
            match now {
                2150 | 2250 | 2350 | 2450 => original.firmware.press(Button::Down),
                2550 => original.firmware.press(Button::Right),
                _ => {}
            }
        }
        assert_eq!(original.firmware.control().state, State::Precheck);
        original.received.take();
        original
    }

    fn poll(&mut self, now: u32) {
        let Hardware { spi, adc, heater } = &mut self.hardware;
        self.firmware.set_adc(adc.read());
        self.firmware.poll(now, || {
            let mut data = [0; 2];
            spi.read(&mut data).unwrap();
            let data = u16::from_be_bytes(data);
            self.received.set(Some(data));
            data
        });
        let duty = self.firmware.hardware().duty;
        heater.set_duty_cycle(duty.try_into().unwrap()).unwrap();
    }

    /// The last run of the control loop.
    fn step(&self, time: f64) -> Step {
        let control = self.firmware.control();
        let celsius = |hundredths| f64::from(hundredths) / 100.0;
        Step {
            time,
            rtd: celsius(control.rtd),
            thermocouple: celsius(control.thermocouple),
            shown: celsius(control.temperature),
            target: control.target.into(),
            duty: f64::from(self.firmware.hardware().duty) / f64::from(PWM_STEPS),
            state: match control.state {
                State::Precheck => port::State::Precheck,
                State::Heating => port::State::Heating,
                State::Done => port::State::Done,
                State::Error => port::State::Error,
                state => panic!("{state:?} at {time} s"),
            },
        }
    }
}

/// The hardware of the port.
struct Received(Rc<Cell<Option<u16>>>);

impl spi::ErrorType for Received {
    type Error = Infallible;
}

impl SpiDevice for Received {
    fn transaction(&mut self, operations: &mut [Operation<'_, u8>]) -> Result<(), Infallible> {
        let [Operation::Read(data)] = operations else {
            panic!("the MAX6675 is only read");
        };
        let received = self.0.take().expect("C reads it at the same time");
        data.copy_from_slice(&received.to_be_bytes());
        Ok(())
    }
}

struct Adc(AdcPin);

impl port::AdcChannel for Adc {
    fn read(&mut self) -> f32 {
        self.0.read().into()
    }
}

struct NoHeater;

impl pwm::ErrorType for NoHeater {
    type Error = Infallible;
}

impl SetDutyCycle for NoHeater {
    fn max_duty_cycle(&self) -> u16 {
        PWM_STEPS
    }

    fn set_duty_cycle(&mut self, _: u16) -> Result<(), Infallible> {
        Ok(())
    }
}

/// Every run of the control loop, and the temperature of the plate in °C.
fn simulate(bench: &Bench, seconds: f64) -> (Vec<Step>, Signal) {
    let deck = bench.netlist().deck();
    let plate = deck.voltage("/PLATE").unwrap();
    let tran = Tran::new(10e-3, seconds).probe(&plate);
    let analysis = deck.analysis(&tran);

    let mut steps = vec![];
    let mut script = bench.script();
    let simulation = with_controller(
        |hardware| {
            let received = Rc::new(Cell::new(None));
            let adc = Adc(hardware.adc.clone());
            let ported = port::Firmware::new(Received(received.clone()), adc, NoHeater);
            (Original::start(hardware, received), ported)
        },
        |(original, ported), time| {
            let now = (time * 1e3).round() as u32;
            original.poll(Original::START + now);
            ported.poll(now);
            assert_eq!(original.received.get(), None, "only C read it at {time} s");
            if now.is_multiple_of(CONTROL_PERIOD) {
                let duty = ported.control();
                let expected = original.firmware.control();
                let step = original.step(time);
                assert_eq!(
                    (
                        ported.control.state,
                        i32::from(ported.thermocouple),
                        i32::from(ported.rtd),
                        i32::from(ported.control.temperature),
                        i32::from(ported.control.target),
                        u32::from(duty),
                    ),
                    (
                        step.state,
                        expected.thermocouple,
                        expected.rtd,
                        expected.temperature,
                        expected.target,
                        original.firmware.hardware().duty,
                    ),
                    "the port (left) and C at {time} s"
                );
                steps.push(step);
            }
        },
        |models| analysis.run_with(models.with(PANEL, &mut script)),
    );
    let result = without_warnings(simulation.unwrap()).unwrap();
    let result = result.result(&tran).unwrap();
    (steps, result.signal(&plate).unwrap())
}

#[test]
fn profile() {
    let (steps, plate) = simulate(&BENCH, 361.0);
    for step in steps
        .iter()
        .filter(|step| (10.0..200.0).contains(&step.time))
    {
        assert!((step.shown - step.target).abs() < 5.0, "{step:?}");
    }
    let peak = plate.max();
    println!("peak {:.1} °C at {:.0} s", peak.value, peak.at);
    assert!((230.0..240.0).contains(&peak.value), "{peak:?}");
    assert!(steps.iter().all(|step| step.state != port::State::Error));
    let done = steps.iter().find(|step| step.state == port::State::Done);
    println!("{done:?}");
    assert!((done.unwrap().time - 360.0).abs() < 0.5);
}

/// The faults of `reflow_hot_plate/tests/closed_loop.rs`, but for the shorted MOSFET, which needs a long simulation.
#[test]
fn faults() {
    for (fault, fault_at, within) in [
        (Fault::ThermocoupleOpen, 20.0, 2.0),
        (Fault::ThermocoupleLoose, 20.0, 15.0),
        (Fault::Rtd, 8.0, 15.0),
    ] {
        let name = fault.control().unwrap();
        let bench = Bench {
            fault,
            fault_at,
            ..BENCH
        };
        let (steps, _) = simulate(&bench, fault_at + within + 1.0);
        let stop = steps
            .iter()
            .position(|step| step.state == port::State::Error);
        let stop = stop.unwrap_or_else(|| panic!("{name}: it does not stop"));
        let after = steps[stop].time - fault_at;
        println!("{name}: stops {after:.1} s after it");
        assert!(after > 1.0 && after < within, "{name}: {after}");
        assert!(steps[stop..].iter().all(|step| step.duty == 0.0));
    }
}
