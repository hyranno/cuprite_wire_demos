//! The original firmware of the charge controller, unmodified, in a process of its own: `build.py` builds it with Zephyr for this
//! computer, and [`Firmware`] is the microcontroller of a simulation that runs it.
//!
//! Each millisecond, as the real one samples its inputs, the firmware gets the codes of the ADC, and tells the duty
//! cycle and what is on. It waits for the simulation, and the simulation for it, so the speed of neither matters.
//! `glue/link.c` is the other end.
//!
//! The drivers for the hardware are the emulated ones of the original. Those for the STM32 are not tested here.

use cuprite_wire::spice::{
    cosim::{
        ControlCharacteristics, CosimDevice, DeviceIo, DeviceModel,
        peripherals::{Adc, Periodic},
    },
    digital::InputCharacteristics,
};
use std::{
    fs::{self, File},
    io::{PipeReader, PipeWriter, Read, Write, pipe},
    os::{fd::AsRawFd, unix::process::CommandExt},
    path::PathBuf,
    process::{self, Child, Command, Stdio},
    sync::atomic::{AtomicU32, Ordering},
};

/// The state of the charger in the firmware.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Charger {
    Idle,
    Bulk,
    /// At the voltage of a full battery, until the current is small.
    Topping,
    /// At a lower voltage, which keeps the battery full.
    Float,
    Equalization,
    Follower,
}

/// What limits the converter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Off,
    /// The power of the panel: the firmware looks for its maximum.
    MaximumPower,
    /// The current or the voltage of the battery side.
    BatteryCurrent,
    BatteryVoltage,
    /// The same of the panel side.
    SolarCurrent,
    SolarVoltage,
    Temperature,
}

/// Bits of [`Status::errors`].
pub const BATTERY_OVERVOLTAGE: u32 = 1 << 1;
pub const UPPER_MOSFET_SHORT: u32 = 1 << 14;
/// Bits of [`Status::load_errors`].
pub const LOAD_SHEDDING: u32 = 1 << 0;
pub const LOAD_VOLTAGE_DIP: u32 = 1 << 4;

/// What the firmware tells each millisecond.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Status {
    /// In seconds, since the start of the firmware and of the simulation.
    pub time: f64,
    pub duty: f64,
    pub converter_on: bool,
    pub load_on: bool,
    pub charger: Charger,
    pub control: Control,
    pub errors: u32,
    pub load_errors: u32,
}

impl Status {
    const SIZE: usize = 32;

    /// `out` of `glue/link.c`.
    fn decode(bytes: [u8; Self::SIZE]) -> Self {
        let word = |i: usize| <[u8; 4]>::try_from(&bytes[4 * i..4 * i + 4]).unwrap();
        let number = |i| u32::from_ne_bytes(word(i));
        Status {
            time: f64::from(number(0)) * 1e-3,
            duty: f32::from_ne_bytes(word(1)).into(),
            converter_on: number(2) != 0,
            load_on: number(3) != 0,
            charger: match number(4) {
                0 => Charger::Idle,
                1 => Charger::Bulk,
                2 => Charger::Topping,
                3 => Charger::Float,
                4 => Charger::Equalization,
                5 => Charger::Follower,
                other => unreachable!("state {other} of the charger"),
            },
            control: match number(5) {
                0 => Control::Off,
                1 => Control::MaximumPower,
                2 => Control::BatteryCurrent,
                3 => Control::BatteryVoltage,
                4 => Control::SolarCurrent,
                5 => Control::SolarVoltage,
                6 => Control::Temperature,
                other => unreachable!("state {other} of the converter"),
            },
            errors: number(6),
            load_errors: number(7),
        }
    }
}

/// What the ADC measures, in the order of `glue/link.c`.
const INPUTS: [&str; 4] = ["v_solar", "v_battery", "i_inductor", "i_load"];
/// The firmware of the board sets this reference.
const ADC_REFERENCE: f64 = 2.048;
const LOGIC_HIGH: f64 = 3.3;

/// The pins of the microcontroller that the control uses. Instead of the two PWM signals it has their duty cycle, and `converter`
/// for whether there are any, each as a voltage from 0 V to 1 V: the circuit has an averaged converter.
pub fn mcu() -> CosimDevice {
    let control = |initial| ControlCharacteristics::new(10e-6).with_initial(initial);
    INPUTS
        .into_iter()
        .fold(CosimDevice::new("mcu"), |device, pin| {
            device.input(pin, InputCharacteristics::cmos(LOGIC_HIGH))
        })
        .control("duty", control(0.0))
        .control("converter", control(0.0))
        .control("load_disable", control(LOGIC_HIGH))
}

/// The process of the firmware, as the model of [`mcu`].
pub struct Firmware {
    child: Child,
    to: PipeWriter,
    from: PipeReader,
    tick: Periodic,
    adcs: [Adc; 4],
    console: PathBuf,
    /// One for each millisecond.
    pub log: Vec<Status>,
}

impl Firmware {
    /// Starts the program that the environment variable `MPPT_FIRMWARE` names. Each process begins with empty memory.
    pub fn start() -> Self {
        let program = std::env::var_os("MPPT_FIRMWARE").expect(
            "MPPT_FIRMWARE has the path of zephyr.exe, which mppt_2420_hc/firmware/build.py makes",
        );
        static STARTED: AtomicU32 = AtomicU32::new(0);
        let number = STARTED.fetch_add(1, Ordering::Relaxed);
        let console = format!("mppt_2420_hc_{}_{number}.log", process::id());
        let console = std::env::temp_dir().join(console);
        let (input, to) = pipe().unwrap();
        let (from, output) = pipe().unwrap();

        let mut command = Command::new(&program);
        command
            .arg("--flash_in_ram")
            .stdin(Stdio::null())
            .stdout(File::create(&console).unwrap());
        let ends = [(input.as_raw_fd(), 100), (output.as_raw_fd(), 101)];
        // SAFETY: between fork and exec only dup2 is called, which is safe there.
        unsafe {
            command.pre_exec(move || {
                for (from, to) in ends {
                    if libc::dup2(from, to) < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
                Ok(())
            });
        }
        let child = command
            .spawn()
            .unwrap_or_else(|error| panic!("{}: {error}", program.display()));
        Firmware {
            child,
            to,
            from,
            tick: Periodic::new(1e-3, 1e-3),
            adcs: INPUTS.map(|pin| Adc::new(pin, 12, ADC_REFERENCE)),
            console,
            log: vec![],
        }
    }

    /// What the firmware printed.
    pub fn console(&self) -> String {
        fs::read_to_string(&self.console).unwrap()
    }
}

impl DeviceModel for Firmware {
    fn step(&mut self, io: &mut DeviceIo<'_>) {
        if !self.tick.due(io) {
            return;
        }
        let mut bytes = [0; Status::SIZE];
        if let Err(error) = self.from.read_exact(&mut bytes) {
            panic!("the firmware ended: {error}\n{}", self.console());
        }
        let status = Status::decode(bytes);
        assert!((status.time - io.time()).abs() < 1e-6, "{status:?}");
        let last = self.log.last();
        if last.is_none_or(|last| last.duty != status.duty) {
            io.set_voltage("duty", status.duty);
        }
        if last.is_none_or(|last| last.converter_on != status.converter_on) {
            io.set_voltage("converter", status.converter_on.into());
        }
        if last.is_none_or(|last| last.load_on != status.load_on) {
            let volts = if status.load_on { 0.0 } else { LOGIC_HIGH };
            io.set_voltage("load_disable", volts);
        }
        self.log.push(status);

        let codes = self.adcs.each_ref().map(|adc| adc.read(io) as u16);
        self.to
            .write_all(&codes.map(u16::to_ne_bytes).concat())
            .unwrap();
    }
}

impl Drop for Firmware {
    fn drop(&mut self) {
        // It waits for values that do not come any more.
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_file(&self.console);
    }
}
