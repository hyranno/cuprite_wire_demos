//! The test bench of the whole loop: the firmware switches the heater, the plate gets hot, and the firmware reads its
//! sensors. The tests in `tests/closed_loop.rs` and the page in `web/` run the same one.
//!
//! The switch of the heater and the circuit of the PT100 are those of the control board. The firmware is a port of the
//! original (`firmware/`) that runs together with ngspice, on the pins that `cuprite_wire_embedded_hal` gives it. The tests
//! in `c_firmware/` put the original itself there ([`with_controller`]). **The thermal values of the plate are assumed** ([`Plate`]): the original has none, and nobody has measured them. What
//! depends on them is said at the tests.
//!
//! Simplified: the supply holds its 24 V, the plate has the same temperature everywhere, the average of 100 samples
//! of the converter is one sample, as nothing here makes noise, and the lines of the SPI bus are not in the circuit: the
//! MAX6675 gets whole transactions.

pub mod common;

use common::{ground, name, source, to_spice};
use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    spice::{
        IndependentSource, SpiceNetlist,
        cosim::{
            ControlCharacteristics, CosimDevice, DeviceIo, DeviceModel, DeviceModels, DevicePins,
        },
        devices::Behavioral,
        digital::{InputCharacteristics, OutputCharacteristics},
        variation::Parameter,
    },
};
use cuprite_wire_embedded_hal::{AdcPin, Board, PwmChannel, SpiChip, SpiDeviceHandle, full_duplex};
use embedded_hal::spi::Operation;
use reflow_hot_plate::control_board::{heater_driver::HeaterDriver, temperature::Pt100};
use reflow_hot_plate_firmware::{
    ADC_BITS, ADC_REFERENCE, AdcChannel, CONTROL_PERIOD, Firmware, PWM_PERIOD, PWM_STEPS, State,
};

const AMBIENT: f64 = 25.0;

/// The heat of the plate. Only the resistance of the heater is from the original.
#[derive(Clone, Copy)]
pub struct Plate {
    /// J/K. The aluminium of 80 mm x 80 mm x 1.6 mm alone has about 24 J/K.
    pub capacity: f64,
    /// K/W, to the air.
    pub resistance: f64,
    /// Seconds that each sensor is behind the plate.
    pub lag: f64,
}

/// With a small board on it.
pub const PLATE: Plate = Plate {
    capacity: 40.0,
    resistance: 3.0,
    lag: 3.0,
};

/// What breaks, at [`Bench::fault_at`].
#[derive(Clone, Copy, PartialEq)]
pub enum Fault {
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
pub struct Bench {
    pub plate: Plate,
    pub fault: Fault,
    /// In seconds.
    pub fault_at: f64,
    /// The resistors of the bridge, of 1 %: above the sensor, and the top and the bottom one of the other side.
    pub bridge: [f64; 3],
}

pub const BENCH: Bench = Bench {
    plate: PLATE,
    fault: Fault::None,
    fault_at: 0.0,
    bridge: [1000.0, 1000.0, 100.0],
};

/// The device that stands for who looks at the bench from outside: it changes the plate and breaks things while the circuit
/// runs. Its model is [`Script`] in the tests, and the page in a browser.
pub const PANEL: &str = "panel";

impl Fault {
    /// The control of the panel that makes this fault: 0 V, or 1 V when it is broken.
    pub fn control(self) -> Option<&'static str> {
        match self {
            Fault::None => None,
            Fault::Rtd => Some("rtd_broken"),
            Fault::ThermocoupleOpen => Some("thermocouple_open"),
            Fault::ThermocoupleLoose => Some("thermocouple_loose"),
            Fault::MosfetShort => Some("mosfet_short"),
        }
    }
}

const FAULTS: [Fault; 4] = [
    Fault::Rtd,
    Fault::ThermocoupleOpen,
    Fault::ThermocoupleLoose,
    Fault::MosfetShort,
];

/// The model of the [`PANEL`] that breaks something at [`Bench::fault_at`].
pub struct Script {
    fault: Fault,
    fault_at: f64,
}

impl DeviceModel for Script {
    fn step(&mut self, io: &mut DeviceIo<'_>) {
        let Some(control) = self.fault.control() else {
            return;
        };
        if io.time() < self.fault_at {
            io.wake_at(self.fault_at);
        } else {
            let pin = io.pin_index(control);
            io.set_voltage(pin, 1.0);
        }
    }
}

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
    /// High: the thermocouple is open.
    open: InputCharacteristics,
}

struct Max6675 {
    /// It starts a conversion when it has been read, so a value is as old as the one before.
    conversion: u16,
}

impl Max6675 {
    /// 12 bits of 0.25 °C from bit 3 on, and bit 2 for an open thermocouple.
    fn convert(&mut self, io: &DeviceIo<'_>) {
        let quarters = (io.voltage(Converter::THERMOCOUPLE) * 4.0).clamp(0.0, 4095.0) as u16;
        let open = io.voltage(Converter::OPEN) > 0.5;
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
pub struct Step {
    pub time: f64,
    /// In °C, as the firmware has them.
    pub rtd: f64,
    pub thermocouple: f64,
    pub shown: f64,
    pub target: f64,
    /// 0 to 1.
    pub duty: f64,
    pub state: State,
}

impl Bench {
    /// The [`PANEL`] of this bench. It reads the temperature of the plate as `plate`, 1 V for 1 °C.
    pub fn panel(&self) -> CosimDevice {
        let control = |initial| ControlCharacteristics::new(1e-3).with_initial(initial);
        let device = CosimDevice::new(PANEL)
            .control("capacity", control(self.plate.capacity))
            .control("lag", control(self.plate.lag))
            // It takes no current.
            .input(
                "plate",
                InputCharacteristics::cmos(1.0).with_capacitance(0.0),
            );
        FAULTS
            .into_iter()
            .filter_map(Fault::control)
            .fold(device, |device, fault| device.control(fault, control(0.0)))
    }

    pub fn script(&self) -> Script {
        Script {
            fault: self.fault,
            fault_at: self.fault_at,
        }
    }

    pub fn netlist(&self) -> SpiceNetlist {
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
            open: InputCharacteristics::cmos(1.0),
        };
        let converter = c.instantiate_part(Named("max6675", converter.device("max6675")));
        c.connect(converter.gnd, gnd);

        let plate = c.instantiate_part(Named("plate", self.heat()));
        let panel = c.instantiate_part(Named(PANEL, self.panel()));
        c.connect(panel["gnd"], gnd);
        c.connect(panel["plate"], plate["temperature"]);
        c.connect(panel["thermocouple_open"], converter.open);
        for control in [
            "capacity",
            "lag",
            "rtd_broken",
            "thermocouple_loose",
            "mosfet_short",
        ] {
            c.connect(panel[control], plate[control]);
        }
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

    /// The heater, the plate and its two sensors. The temperatures are voltages, 1 V for 1 °C. What gets warm is a
    /// capacitor of 1 F or 1 mF, and its current is what changes with the heat capacity or the lag, as these are controls.
    fn heat(&self) -> Behavioral {
        let resistance = self.plate.resistance;
        // 2.74 Ω cold and 4.81 Ω at 200 °C more, by the notes of the author.
        let heater = format!("(2.74*(1 + 3.777e-3*(V(temperature,ref) - {AMBIENT})))");
        // ngspice starts its search for the operating point with 0 V everywhere, and must not divide by it.
        let (capacity, lag) = ("max(V(capacity,ref), 1)", "max(V(lag,ref), 0.1)");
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
                "capacity",
                "lag",
                "rtd_broken",
                "thermocouple_loose",
                "mosfet_short",
                "ref",
            ],
            [
                format!("Bheater supply switched I = V(supply,switched)/{heater}"),
                format!(
                    "Bheat ref temperature I = (V(supply,switched)*V(supply,switched)/{heater} \
                     - (V(temperature,ref) - {AMBIENT})/{resistance})/{capacity}"
                ),
                "Cplate temperature ref 1".into(),
                // The sensors take no heat from the plate.
                format!("Brtd ref rtd I = 1m*V(temperature,rtd)/{lag}"),
                "Crtd rtd ref 1m".into(),
                format!("Bsensor hot rtd2 I = V(hot,rtd2)/{sensor}"),
                "Rwire3 rtd2 rtd3 1m".into(),
                "Swire1 rtd1 hot rtd_broken ref closed".into(),
                // Off the plate it cools down ten times slower.
                format!(
                    "Bthermocouple ref thermocouple I = V(thermocouple_loose,ref) > 0.5 \
                     ? 0.1m*({AMBIENT} - V(thermocouple,ref))/{lag} \
                     : 1m*V(temperature,thermocouple)/{lag}"
                ),
                "Cthermocouple thermocouple ref 1m".into(),
                "Sshort switched ref mosfet_short ref shorted".into(),
                ".model closed SW(VT=0.5 VH=0 RON=1e9 ROFF=1m)".into(),
                ".model shorted SW(VT=0.5 VH=0 RON=10m ROFF=1e9)".into(),
            ],
        )
    }
}

/// The hardware of the microcontroller that a firmware gets.
pub struct Hardware {
    /// The MAX6675.
    pub spi: SpiDeviceHandle,
    /// The converter for the PT100, of [`ADC_BITS`].
    pub adc: AdcPin,
    /// Its duty cycle is in [`PWM_STEPS`].
    pub heater: PwmChannel,
}

/// Runs the bench by `run`, which gets the models of the microcontroller and of the MAX6675 and adds that of the [`PANEL`].
/// `on_step` gets each run of the control loop.
pub fn with_firmware<R>(
    mut on_step: impl FnMut(Step),
    run: impl FnOnce(DeviceModels<'_>) -> R,
) -> R {
    with_controller(
        |hardware| Firmware::new(hardware.spi, Pt100Adc(hardware.adc), hardware.heater),
        |firmware, time| {
            let now = (time * 1e3).round() as u32;
            firmware.poll(now);
            if !now.is_multiple_of(CONTROL_PERIOD) {
                return;
            }
            let duty = firmware.control();
            let celsius = |hundredths: i16| f64::from(hundredths) / 100.0;
            on_step(Step {
                time,
                rtd: celsius(firmware.rtd),
                thermocouple: celsius(firmware.thermocouple),
                shown: celsius(firmware.control.temperature),
                target: f64::from(firmware.control.target),
                duty: f64::from(duty) / f64::from(PWM_STEPS),
                state: firmware.control.state,
            });
        },
        run,
    )
}

/// As [`with_firmware`], for any firmware: `start` makes it at the start of the simulation, and `poll` runs it with the
/// time in seconds, from 0 on and every 10 ms.
pub fn with_controller<T, R>(
    start: impl FnOnce(Hardware) -> T,
    mut poll: impl FnMut(&mut T, f64),
    run: impl FnOnce(DeviceModels<'_>) -> R,
) -> R {
    let board = Board::new();
    let hardware = Hardware {
        // 72 MHz / 256
        spi: board.spi_device("max6675", 281.25e3, Max6675 { conversion: 0 }),
        adc: board.adc(Mcu::PT100, ADC_BITS, ADC_REFERENCE),
        heater: board.pwm(Mcu::HEATER, PWM_PERIOD, PWM_STEPS),
    };
    let clock = board.clone();
    let mut firmware = cuprite_wire_embedded_hal::Firmware::new(
        &board,
        LOOP_PERIOD,
        move || start(hardware),
        move |firmware| poll(firmware, clock.time()),
    );
    run(DeviceModels::new().with_peers("mcu", &board.peer_devices(), &mut firmware))
}
