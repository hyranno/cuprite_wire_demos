//! The original firmware of the sensor, unmodified, in a process of its own: `build.py` builds it with Zephyr for this computer, and
//! [`Soc`] is the microcontroller of a simulation that runs it.
//!
//! The firmware asks the circuit only when it uses the hardware or has nothing to do, each time with the time
//! of its own clock (`glue/soc.c` is the other end). The simulation goes on to that time and then answers. So a long sleep is one
//! request, and the PWM is the only thing that needs many steps.
//!
//! The currents are those of the datasheets ([`amps`]). **The firmware says what is on and when, the datasheets say
//! what that takes**, and nothing here comes from a measurement of the board but [`EVENT_CPU`].

use cuprite_wire::spice::{
    cosim::{DeviceIo, DevicePins, FirmwareProcess, SupplyCharacteristics},
    digital::{InputCharacteristics, OutputCharacteristics},
};
use cuprite_wire_embedded_hal::{
    AdcChannel, AdcPin, Board, Delay, I2cBusHandle, I2cChip, OutputPinHandle, PowerModes,
};
use embassy_futures::join::join3;
use embedded_hal::{
    digital::OutputPin,
    i2c::{ErrorKind, I2c, Operation},
};
use embedded_hal_async::delay::DelayNs;
use std::{
    cell::RefCell,
    env,
    fs::{self, File},
    path::PathBuf,
    process::{self, Command},
    rc::Rc,
    sync::atomic::{AtomicU32, Ordering},
    time::Duration,
};

/// Typical currents at 3 V and 25 °C, in amperes: nRF52840 Product Specification v1.1 (pages 56 to 60, 97 and 354), with the
/// DC/DC converter, as the devicetree of the board sets it, and SHTC3 datasheet version 4, page 3.
pub mod amps {
    /// All of the RAM, and the clock for the next wake-up. The datasheet has 3.16 µA with the RC oscillator (0.7 µA). The board has
    /// a crystal (0.23 µA), which Zephyr takes by default.
    pub const SLEEP: f64 = 3.16e-6 - 0.7e-6 + 0.23e-6;
    /// The CPU, from flash, with the RC oscillator and with the crystal of the radio.
    pub const CPU: f64 = 3.1e-3;
    pub const CPU_WITH_CRYSTAL: f64 = 3.3e-3;
    /// The radio at +8 dBm, with its crystal.
    pub const SEND: f64 = 16.4e-3;
    /// While it starts: the value for +4 dBm, as there is none for +8 dBm.
    pub const RAMP_UP: f64 = 5.2e-3;
    /// ASSUMED: the datasheet has no current of the PWM. This is a timer that runs at the same 16 MHz.
    pub const PWM: f64 = 595e-6;
    /// ASSUMED, for the same reason: a timer at 1 MHz in place of the I2C.
    pub const I2C: f64 = 418e-6;

    pub const SHTC3_SLEEP: f64 = 0.3e-6;
    pub const SHTC3_IDLE: f64 = 45e-6;
    pub const SHTC3_MEASURES: f64 = 430e-6;
}

/// ASSUMED: how long the CPU works each time that it wakes up. Code takes no time in the simulation.
pub const WAKE_CPU: f64 = 200e-6;
/// How long the CPU works for each advertisement. **Fitted** to the 807 µA that the author measured with an interval of 30 ms. It stands for
/// everything that the datasheets do not tell: the Bluetooth stack, and the start of the crystal.
pub const EVENT_CPU: f64 = 2.24e-3;
/// From the start of the transmitter until it sends (datasheet, page 358), without the fast mode.
const RAMP_UP_TIME: f64 = 140e-6;
/// The time of an SHTC3 measurement (page 4).
const SHTC3_TIME: f64 = 10.8e-3;

/// The microcontroller in the circuit.
#[derive(DevicePins)]
pub struct SocPins {
    pub vdd: SupplyCharacteristics,
    pub pwm: OutputCharacteristics,
    pub light_supply: OutputCharacteristics,
    pub light_level: InputCharacteristics,
    pub soil_level: InputCharacteristics,
}

impl SocPins {
    /// With pins of this resistance, for a cell of `volts`.
    pub fn new(volts: f64, pin_ohms: f64) -> Self {
        let output = || OutputCharacteristics::cmos(volts).with_resistance(pin_ohms);
        SocPins {
            vdd: SupplyCharacteristics::new(1e-6).with_initial(amps::CPU),
            pwm: output().with_edges(10e-9, 10e-9),
            light_supply: output(),
            light_level: InputCharacteristics::cmos(volts),
            soil_level: InputCharacteristics::cmos(volts),
        }
    }
}

/// The supply of the temperature sensor. Its bus is not electrical here.
#[derive(DevicePins)]
pub struct Shtc3Pins {
    pub vdd: SupplyCharacteristics,
}

impl Default for Shtc3Pins {
    fn default() -> Self {
        Shtc3Pins {
            vdd: SupplyCharacteristics::new(1e-6).with_initial(amps::SHTC3_SLEEP),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cpu {
    Works,
    Sleeps,
}

/// An advertisement. The CPU works for it before it is sent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Radio {
    Off,
    Prepares,
    RampsUp,
    Sends,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Peripheral {
    Off,
    Pwm,
    I2c,
}

/// What the firmware asks (`enum soc_call` in `glue/soc.h`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Call {
    Idle,
    Gpio,
    Pwm,
    Adc,
    I2cWrite,
    I2cRead,
    AdvertisingStarts,
    AdvertisingStops,
}

const CALLS: [Call; 8] = [
    Call::Idle,
    Call::Gpio,
    Call::Pwm,
    Call::Adc,
    Call::I2cWrite,
    Call::I2cRead,
    Call::AdvertisingStarts,
    Call::AdvertisingStops,
];

#[derive(Clone, Debug)]
pub struct Request {
    /// In seconds.
    pub time: f64,
    pub call: Call,
    a: u32,
    b: u32,
    /// Of an advertisement: its data.
    pub data: Vec<u8>,
}

/// The process of the firmware.
struct Link(FirmwareProcess);

impl Link {
    fn start(program: &PathBuf, console: &PathBuf) -> Self {
        let mut command = Command::new(program);
        command.stdout(File::create(console).expect("a file for the console"));
        let process = FirmwareProcess::start(&mut command, Duration::from_secs(10));
        Link(process.expect("the firmware starts"))
    }

    /// `FirmwareProcess` answers at once, but the answer here is known only at the time of the request. So each request takes two exchanges.
    fn request(&mut self) -> Request {
        let mut bytes = [0; 64];
        self.0
            .exchange(&mut bytes, &[0])
            .expect("the firmware runs");
        let word = |at: usize| u32::from_ne_bytes(bytes[at..at + 4].try_into().unwrap());
        let micros = u64::from_ne_bytes(bytes[..8].try_into().unwrap());
        Request {
            time: micros as f64 * 1e-6,
            call: CALLS[word(8) as usize],
            a: word(12),
            b: word(16),
            data: bytes[24..24 + word(20) as usize].to_vec(),
        }
    }

    fn reply(&mut self, value: i32, data: [u8; 12]) {
        let mut bytes = [0; 16];
        bytes[..4].copy_from_slice(&value.to_ne_bytes());
        bytes[4..].copy_from_slice(&data);
        self.0
            .exchange(&mut [0], &bytes)
            .expect("the firmware runs");
    }
}

/// The microcontroller with the firmware.
#[derive(Clone)]
pub struct Soc {
    pub board: Board,
    delay: Delay,
    pwm: OutputPinHandle,
    light_supply: OutputPinHandle,
    vdd: AdcPin,
    light_level: AdcPin,
    soil_level: AdcPin,
    i2c: I2cBusHandle,
    pub cpu: PowerModes<Cpu>,
    pub radio: PowerModes<Radio>,
    pub peripheral: PowerModes<Peripheral>,
    /// All requests so far.
    pub log: Rc<RefCell<Vec<Request>>>,
}

/// The highest voltage of the ADCs of the board, which here are voltmeters.
const VOLTMETER: f64 = 4.0;

impl Soc {
    /// `shtc3` is the name of the device with [`Shtc3Pins`].
    pub fn new(shtc3: &str) -> Self {
        let board = Board::new();
        let vdd = SocPins::VDD;
        Soc {
            delay: board.delay(),
            pwm: board.output_pin(SocPins::PWM),
            light_supply: board.output_pin(SocPins::LIGHT_SUPPLY),
            vdd: board.adc(vdd, 16, VOLTMETER),
            light_level: board.adc(SocPins::LIGHT_LEVEL, 16, VOLTMETER),
            soil_level: board.adc(SocPins::SOIL_LEVEL, 16, VOLTMETER),
            i2c: board
                .i2c_bus(100e3)
                .with_chip(shtc3, 0x70, Shtc3::default()),
            cpu: board.power_modes(vdd, Cpu::Works, |mode| match mode {
                Cpu::Works => amps::CPU,
                Cpu::Sleeps => amps::SLEEP,
            }),
            radio: board.power_modes(vdd, Radio::Off, |mode| match mode {
                Radio::Off => 0.0,
                Radio::Prepares => amps::CPU_WITH_CRYSTAL,
                Radio::RampsUp => amps::RAMP_UP,
                Radio::Sends => amps::SEND,
            }),
            peripheral: board.power_modes(vdd, Peripheral::Off, |mode| match mode {
                Peripheral::Off => 0.0,
                Peripheral::Pwm => amps::PWM,
                Peripheral::I2c => amps::I2C,
            }),
            log: Rc::default(),
            board,
        }
    }

    async fn until(&self, time: f64) {
        let mut delay = self.delay.clone();
        // `delay_ns` has 32 bits: 4.3 s.
        let millis = ((time - self.board.time()) * 1e3).max(0.0) as u32;
        if millis > 0 {
            delay.delay_ms(millis).await;
        }
        let nanos = ((time - self.board.time()) * 1e9).round();
        if nanos >= 1.0 {
            delay.delay_ns(nanos as u32).await;
        }
    }

    /// The pin of the PWM, 1 µs high and 1 µs low.
    async fn toggle(&self, end: f64) {
        let mut pin = self.pwm.clone();
        let start = self.board.time();
        for edge in 0..((end - start) / 1e-6).round() as u32 {
            pin.set_state((edge % 2 == 0).into()).unwrap();
            self.until(start + f64::from(edge + 1) * 1e-6).await;
        }
    }

    /// The CPU works after it was woken up, and then sleeps.
    async fn work(&self, woken: f64, end: f64) {
        let done = (woken + WAKE_CPU).min(end);
        if done > self.board.time() {
            self.cpu.enter(Cpu::Works);
            self.until(done).await;
        }
        if done < end {
            self.cpu.enter(Cpu::Sleeps);
        }
    }

    async fn advertise(&self, advertising: &mut Advertising, end: f64) {
        let mut delay = self.delay.clone();
        let packet = (advertising.packet_time() * 1e6).round() as u32;
        let ramp_up = (RAMP_UP_TIME * 1e6).round() as u32;
        while advertising.next + advertising.length() < end {
            self.until(advertising.next).await;
            self.radio.enter(Radio::Prepares);
            delay.delay_us((EVENT_CPU * 1e6).round() as u32).await;
            for _channel in 0..3 {
                self.radio.enter(Radio::RampsUp);
                delay.delay_us(ramp_up).await;
                self.radio.enter(Radio::Sends);
                delay.delay_us(packet).await;
            }
            self.radio.enter(Radio::Off);
            advertising.schedule();
        }
    }

    /// Starts `program`, and answers its requests.
    pub async fn run(mut self, program: PathBuf) {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let console = env::temp_dir().join(format!("b_parasite_{}_{count}.log", process::id()));
        let mut link = Link::start(&program, &console);
        // The process has it open, and nobody else needs it.
        let _ = fs::remove_file(&console);
        self.log.borrow_mut().clear();
        let mut pwm_runs = false;
        let mut advertising = None;
        let mut woken = 0.0;
        loop {
            let request = link.request();
            let end = request.time;
            assert!(end > self.board.time() - 1e-6, "{request:?} is late");
            // `soc.c` asks after the time of the transfer.
            if matches!(request.call, Call::I2cRead | Call::I2cWrite) {
                self.peripheral.enter(Peripheral::I2c);
            } else if self.peripheral.mode() == Peripheral::I2c && end - self.board.time() > 0.5e-9
            {
                // Not if only the rounding of the times differs, as `until` does not wait then.
                self.peripheral.enter(Peripheral::Off);
            }
            let pwm = async {
                if pwm_runs {
                    self.toggle(end).await;
                }
            };
            let radio = async {
                if let Some(advertising) = &mut advertising {
                    self.advertise(advertising, end).await;
                }
            };
            join3(pwm, self.work(woken, end), radio).await;
            self.until(end).await;

            self.log.borrow_mut().push(request.clone());
            let mut data = [0; 12];
            let mut value = 0;
            match request.call {
                // What the CPU did since it was woken up, which took no time, is taken to come now.
                Call::Idle => woken = end,
                Call::Gpio => self.set_pin(request.a, request.b != 0),
                Call::Pwm => {
                    pwm_runs = request.b > 0;
                    if pwm_runs {
                        // In cycles of 16 MHz.
                        assert_eq!((request.a, request.b), (32, 16));
                        self.peripheral.enter(Peripheral::Pwm);
                    } else {
                        self.peripheral.enter(Peripheral::Off);
                        self.pwm.set_low().unwrap();
                    }
                }
                Call::Adc => value = self.convert(request.a),
                Call::I2cWrite => self.i2c.write(request.a as u8, &request.data).unwrap(),
                Call::I2cRead => {
                    let data = &mut data[..request.b as usize];
                    self.i2c.read(request.a as u8, data).unwrap();
                }
                Call::AdvertisingStarts => {
                    advertising = Some(Advertising {
                        next: end + 1e-3,
                        interval: f64::from(request.a) * 0.625e-3,
                        count: 0,
                        size: request.data.len(),
                    });
                }
                Call::AdvertisingStops => advertising = None,
            }
            link.reply(value, data);
        }
    }

    fn set_pin(&mut self, pin: u32, high: bool) {
        match pin {
            29 => self.light_supply.set_state(high.into()).unwrap(),
            // The LED, which is on only after the start, and P1.10, which is not connected.
            28 | 42 => {}
            other => panic!("the firmware does not use pin {other}"),
        }
    }

    /// 10 bits, a gain of 1/6, and 0.6 V or a quarter of the supply as the reference.
    fn convert(&mut self, input: u32) -> i32 {
        let volts = |pin: &mut AdcPin| f64::from(pin.read()) / 65536.0 * VOLTMETER;
        let vdd = volts(&mut self.vdd);
        let (level, reference) = match input {
            0 => (volts(&mut self.light_level), 0.6),
            1 => (volts(&mut self.soil_level), vdd / 4.0),
            128 => (vdd, 0.6),
            other => panic!("the firmware does not use input {other}"),
        };
        (level / (6.0 * reference) * 1024.0).clamp(0.0, 1023.0) as i32
    }
}

struct Advertising {
    /// When the next one begins.
    next: f64,
    /// The stack may take any between the limits of the firmware. In the pictures of the author it is the shortest.
    interval: f64,
    count: u32,
    /// Of the data, in bytes.
    size: usize,
}

impl Advertising {
    /// At 1 Mbit/s: preamble, access address, header, address of the sender, data and check sum.
    fn packet_time(&self) -> f64 {
        (1 + 4 + 2 + 6 + self.size + 3) as f64 * 8e-6
    }

    fn length(&self) -> f64 {
        EVENT_CPU + 3.0 * (RAMP_UP_TIME + self.packet_time())
    }

    /// The standard adds a random time of up to 10 ms. Here it is 0 ms to 10 ms in a fixed order, each as often.
    fn schedule(&mut self) {
        self.next += self.interval + f64::from(self.count * 7 % 11) * 1e-3;
        self.count += 1;
    }
}

/// The temperature sensor: 25 °C and 50 %, with the current of each of its states.
#[derive(Default)]
struct Shtc3 {
    done: Option<f64>,
}

impl I2cChip for Shtc3 {
    fn step(&mut self, io: &mut DeviceIo<'_>) {
        if let Some(done) = self.done {
            if io.time() >= done - 1e-9 {
                io.set_supply_current(Shtc3Pins::VDD, amps::SHTC3_IDLE);
                self.done = None;
            } else {
                io.wake_at(done);
            }
        }
    }

    fn transaction(
        &mut self,
        io: &mut DeviceIo<'_>,
        operations: &mut [Operation<'_>],
    ) -> Result<(), ErrorKind> {
        for operation in operations {
            match operation {
                // Wake up, sleep, measure
                Operation::Write([0x35, 0x17]) => {
                    io.set_supply_current(Shtc3Pins::VDD, amps::SHTC3_IDLE);
                }
                Operation::Write([0xb0, 0x98]) => {
                    io.set_supply_current(Shtc3Pins::VDD, amps::SHTC3_SLEEP);
                }
                Operation::Write([0x78, 0x66]) => {
                    io.set_supply_current(Shtc3Pins::VDD, amps::SHTC3_MEASURES);
                    let done = io.time() + SHTC3_TIME;
                    self.done = Some(done);
                    io.wake_at(done);
                }
                // The firmware does not look at the check sums.
                Operation::Read(data) => data.copy_from_slice(&[0x66, 0x66, 0, 0x80, 0, 0]),
                other => panic!("the firmware does not send {other:?}"),
            }
        }
        Ok(())
    }
}
