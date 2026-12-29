//! The control of the original firmware in Rust: a port of `pid.c`, `rtd.c`, `max6675.c` and of the timer interrupt in
//! `main.c`, with the constants of their `*_conf.h` (MIT, Ignacy Kajdan; see `NOTICE`).
//!
//! It calculates with the same types as the C code, as some of its behaviour comes from them. Left out are the menu, the
//! display, the LEDs, the buzzer, USB, the buttons and the watchdog. Oddities are kept, and marked with "Kept".
//! The tests in `c_firmware/` compare it with the C code itself.
//!
//! [`Firmware`] reaches the hardware only through the traits of `embedded-hal`, and knows nothing of the simulation.
//! Nobody has run it on a microcontroller.
#![no_std]

use embedded_hal::{pwm::SetDutyCycle, spi::SpiDevice};

/// `TS991AX35T4.h`: the temperature for each second, in °C.
#[rustfmt::skip]
pub const PROFILE: &[u8] = &[
    25, 27, 30, 32, 34, 37, 40, 42, 45, 48, 50, 53, 56, 58, 61, 64, 67, 69, 72, 74, 77, 79, 82, 84, 87, 89, 91,
    93, 95, 97, 99, 101, 103, 105, 106, 108, 109, 111, 112, 114, 115, 116, 117, 118, 119, 120, 121, 122, 122,
    123, 123, 124, 125, 125, 125, 126, 126, 126, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
    127, 127, 127, 127, 127, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 127,
    127, 127, 127, 127, 128, 128, 129, 129, 129, 130, 130, 131, 131, 132, 133, 133, 134, 135, 136, 137, 137, 138,
    139, 140, 141, 142, 143, 145, 146, 147, 148, 149, 151, 152, 153, 155, 156, 157, 159, 160, 162, 163, 165, 166,
    168, 169, 171, 173, 174, 176, 178, 179, 181, 182, 184, 186, 187, 189, 191, 192, 194, 196, 197, 199, 200, 202,
    204, 205, 207, 208, 210, 211, 212, 214, 215, 217, 218, 219, 220, 222, 223, 224, 225, 226, 227, 228, 229, 230,
    231, 232, 232, 233, 234, 234, 235, 235, 236, 236, 236, 237, 237, 237, 237, 237, 237, 237, 237, 237, 237, 236,
    236, 235, 235, 234, 234, 233, 232, 232, 231, 230, 229, 228, 227, 225, 224, 223, 222, 220, 219, 217, 216, 214,
    212, 211, 209, 207, 205, 203, 202, 200, 198, 195, 193, 191, 189, 187, 184, 182, 180, 177, 175, 173, 170, 168,
    165, 163, 160, 158, 155, 152, 150, 147, 145, 142, 139, 137, 134, 132, 129, 126, 124, 121, 118, 116, 113, 111,
    108, 106, 103, 101, 98, 96, 93, 91, 88, 86, 84, 82, 79, 77, 75, 73, 71, 69, 67, 65, 63, 61, 59, 57, 56, 54,
    52, 51, 49, 48, 46, 45, 44, 43, 41, 40, 39, 38, 37, 36, 35, 34, 34, 33, 32, 32, 31, 30, 30, 29, 29, 29, 28,
    28, 28, 28, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 26, 26, 26, 26, 26,
    25, 25, 25, 24, 24, 23, 22, 22, 21, 20, 19,
];

/// Milliseconds between two runs of the control loop (TIM1).
pub const CONTROL_PERIOD: u32 = 100;

/// The PWM of the heater (TIM3): its period in seconds, and the steps of the timer in it.
pub const PWM_PERIOD: f64 = 10e-3;
pub const PWM_STEPS: u16 = 10_000;

/// The bits and the reference of the converter for the PT100.
pub const ADC_BITS: u32 = 12;
pub const ADC_REFERENCE: f64 = 3.3;

/// `RTD_OFFSET` and `MAX6675_OFFSET`, in °C.
pub const RTD_OFFSET: f32 = 5.0;
const MAX6675_OFFSET: f32 = -5.0;

/// `RTD_PROBE_OPEN` and `MAX6675_TC_OPEN`, among the temperatures in hundredths of a degree.
pub const SENSOR_OPEN: i16 = -1;

/// `RTD_CalculateResistance`, and the temperature that `RTD_GetTemperature` makes of it, in °C and without `RTD_OFFSET`.
/// `None` for a negative discriminant. `code` is the average of the 100 samples.
pub fn rtd_celsius(code: f32) -> Option<f32> {
    const A: f32 = 3.9083e-3;
    const B: f32 = -5.775e-7;
    const R0: f32 = 100.0;
    const R1: f32 = 1000.0;
    const R2: f32 = 100.0;
    const R3: f32 = 1000.0;
    const VIN: f32 = 3.3;
    const GAIN: f32 = 6.0;

    let v_out = code * (3.3 / 4095.0) / GAIN;
    let resistance = (R2 * R3 + R3 * (R1 + R2) * v_out / VIN) / (R1 - (R1 + R2) * (v_out / VIN));
    let discriminant = A * A - 4.0 * B * (1.0 - resistance / R0);
    // The `sqrt` of C works with 64 bits, and so does all of this line.
    (discriminant >= 0.0)
        .then(|| ((f64::from(-A) + libm::sqrt(discriminant.into())) / f64::from(2.0 * B)) as f32)
}

/// `RTD_GetTemperature`, in hundredths of a degree.
pub fn rtd_temperature(code: f32) -> i16 {
    match rtd_celsius(code) {
        None => 0,
        Some(celsius) if celsius < 1.0 => SENSOR_OPEN,
        // Kept: above 322.67 °C this does not fit into the 16 bits, which is undefined in C. Here it keeps the lower
        // ones, as gcc for a Cortex-M3 most likely does.
        Some(celsius) => ((celsius + RTD_OFFSET) * 100.0) as i32 as i16,
    }
}

/// `MAX6675_CalculateTemperature`, in hundredths of a degree, of the 16 bits that the converter sends.
pub fn thermocouple_temperature(data: u16) -> i16 {
    if data & 0x4 != 0 {
        SENSOR_OPEN
    } else {
        // Kept: above 327.67 °C this does not fit into the 16 bits either, and keeps the lower ones.
        let hundredths = (u32::from(data >> 3) * 25) as i16;
        (f32::from(hundredths) + MAX6675_OFFSET * 100.0) as i32 as i16
    }
}

/// `PID_GetOutput`.
#[derive(Default)]
struct Pid {
    integral: f32,
    previous_error: f32,
}

impl Pid {
    fn output(&mut self, input: f32, target: f32) -> f32 {
        const KP: f32 = 5.6;
        const KI: f32 = 0.69;
        const KD: f32 = 0.05;
        // Kept: the loop runs every 0.1 s, or 100 ms. The gains go with this number, whatever its unit is.
        const TS: f32 = 100.0;

        let error = target - input;
        let proportional = KP * error;
        self.integral += KI * error * TS;
        let derivative = KD * (error - self.previous_error) / TS;
        self.previous_error = error;

        let output = proportional + self.integral + derivative;
        let saturated = output.clamp(0.0, 100.0);
        if (saturated - output).abs() > 1e-6 {
            self.integral -= KI * error * TS;
        }
        saturated
    }
}

/// `FSM_Device_State`, without those of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Precheck,
    Heating,
    Done,
    Error,
}

/// `FSM_Handle_TypeDef` with [`PROFILE`] selected, from the moment on when the user starts it for the first time after a
/// reset. In C, the controller of a later run starts with the integral that the one before left.
pub struct Control {
    pub state: State,
    /// In hundredths of a degree: the higher one of the two sensors. The display shows it.
    pub temperature: i16,
    /// In °C.
    pub target: u8,
    /// In percent.
    output: f32,
    /// Milliseconds.
    duration: u32,
    error_duration: u8,
    pid: Pid,
}

impl Default for Control {
    fn default() -> Self {
        Control {
            state: State::Precheck,
            temperature: 0,
            target: 0,
            output: 0.0,
            duration: 0,
            error_duration: 0,
            pid: Pid::default(),
        }
    }
}

impl Control {
    /// `HAL_TIM_PeriodElapsedCallback` of TIM1, with the two temperatures in hundredths of a degree. Gives the duty cycle
    /// in steps of the timer, up to [`PWM_STEPS`].
    pub fn tick(&mut self, thermocouple: i16, rtd: i16) -> u16 {
        const TEMPERATURE_MIN: i32 = 10;
        const TEMPERATURE_MAX: i32 = 270;
        const TEMPERATURE_IMPL: i32 = 20;
        const MAXIMUM_CYCLES: u8 = 10;
        const PRECHECK_DEVIATION: i32 = 30;

        self.temperature = thermocouple.max(rtd);
        let temperature = i32::from(self.temperature);
        let error = thermocouple == SENSOR_OPEN
            || rtd == SENSOR_OPEN
            || (i32::from(thermocouple) - i32::from(rtd)).abs() > TEMPERATURE_IMPL * 100
            || !(TEMPERATURE_MIN * 100..=TEMPERATURE_MAX * 100).contains(&temperature);
        if error {
            self.error_duration += 1;
            if self.error_duration > MAXIMUM_CYCLES {
                self.state = State::Error;
                self.error_duration = 0;
            }
        } else {
            self.error_duration = 0;
        }

        match self.state {
            State::Precheck => {
                if temperature < i32::from(PROFILE[0]) * 100 + PRECHECK_DEVIATION * 100 {
                    self.state = State::Heating;
                    self.duration = 0;
                }
            }
            State::Heating => match PROFILE.get((self.duration / 1000) as usize) {
                Some(&target) => {
                    self.target = target;
                    let input = f32::from(self.temperature) / 100.0;
                    self.output = self.pid.output(input, f32::from(target));
                }
                // The output keeps its value for one more period.
                None => self.state = State::Done,
            },
            State::Done | State::Error => {
                self.target = 0;
                self.output = 0.0;
            }
        }
        self.duration += CONTROL_PERIOD;

        // `PWM_SetDutyCycle`: the timer counts to 10000.
        (self.output * f32::from(PWM_STEPS) / 100.0) as u16
    }
}

/// The converter for the PT100. `embedded-hal` 1.0 has no trait for one.
pub trait AdcChannel {
    /// The average of the 100 samples that the DMA keeps in memory.
    fn read(&mut self) -> f32;
}

/// The main loop and the timer interrupt, with the hardware that they use: the MAX6675 on SPI1, the converter for the
/// PT100 and the PWM of the heater.
///
/// As in the C code, an error of the hardware is not looked at.
pub struct Firmware<Spi, Adc, Heater> {
    spi: Spi,
    adc: Adc,
    heater: Heater,
    pub control: Control,
    /// In hundredths of a degree, as of the last run of the control loop.
    pub rtd: i16,
    /// In hundredths of a degree, as of the last answer of the MAX6675.
    pub thermocouple: i16,
    /// When the MAX6675 was asked last, in milliseconds. `None`: long ago.
    received: Option<u32>,
}

impl<Spi: SpiDevice, Adc: AdcChannel, Heater: SetDutyCycle> Firmware<Spi, Adc, Heater> {
    pub fn new(spi: Spi, adc: Adc, heater: Heater) -> Self {
        Firmware {
            spi,
            adc,
            heater,
            control: Control::default(),
            rtd: 0,
            thermocouple: 0,
            received: None,
        }
    }

    /// `MAX6675_ReceiveData`, which the main loop calls all the time. `now` is `HAL_GetTick`, in milliseconds.
    pub fn poll(&mut self, now: u32) {
        if self
            .received
            .is_none_or(|last| now.wrapping_sub(last) > 250)
        {
            self.received = Some(now);
            let mut data = [0; 2];
            if self.spi.read(&mut data).is_ok() {
                self.thermocouple = thermocouple_temperature(u16::from_be_bytes(data));
            }
        }
    }

    /// The interrupt of TIM1, every [`CONTROL_PERIOD`]. Gives the new duty cycle, in steps of the timer.
    pub fn control(&mut self) -> u16 {
        self.rtd = rtd_temperature(self.adc.read());
        let duty = self.control.tick(self.thermocouple, self.rtd);
        let _ = self.heater.set_duty_cycle(duty);
        duty
    }
}
