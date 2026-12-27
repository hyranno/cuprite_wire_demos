//! The rise times of both I2C buses with the pull-ups on the board, simulated with ngspice.
//!
//! The limits are those of the I2C specification (NXP UM10204), not of the datasheets: a rise from 30 % to
//! 70 % of VDD in 1000 ns at 100 kHz and 300 ns at 400 kHz, and 0.4 V for a low level at 3 mA. The capacitances
//! are assumptions, as nothing was measured. The microcontroller and the PMIC are not simulated, nor are the
//! pull-ups inside the microcontroller, which the firmware may turn on.

use cuprite_wire::{
    circuit::{CircuitBuilder, Named},
    naming::NetLabel,
    spice::{
        IndependentSource, SpiceOptions,
        analysis::Tran,
        digital::{DigitalDriver, DigitalSequence, Level, OutputCharacteristics},
        measure::Levels,
        options::SimOptions,
    },
};
use royalblue54l_feather::{
    mcu::{Mcu, McuPorts},
    parts::{Capacitor0402, Resistor0402},
    signals::I2cPorts,
};

const STANDARD_MODE: f64 = 1000e-9;
const FAST_MODE: f64 = 300e-9;
/// The highest voltage that buck 2 can make, which is the worst case for the low level.
const VDD: f64 = 3.3;
const RELEASE: f64 = 1e-6;
const STOP: f64 = 20e-6;

/// Picks a bus of the block.
type Bus = fn(&McuPorts) -> &I2cPorts;
const PMIC_BUS: Bus = |mcu| &mcu.pmic_i2c;
const EXTERNAL_BUS: Bus = |mcu| &mcu.i2c;

/// The parts of the block without a model. None of them matters to the buses but the module, whose pins the
/// test bench replaces. R2 and R3 are not here: they are left out because they are not mounted.
const NOT_SIMULATED: [&str; 11] = [
    "/mcu/button_reset",
    "/mcu/button_user",
    "/mcu/crystal",
    "/mcu/flash/flash",
    "/mcu/led",
    "/mcu/module",
    "/mcu/nfc",
    "/mcu/tp_gnd",
    "/mcu/tp_reset",
    "/mcu/tp_swdclk",
    "/mcu/tp_swdio",
];

/// One line of a bus after a device on it has held it low and released it.
#[derive(Debug)]
struct Line {
    low: f64,
    /// The voltage long after the release.
    released: f64,
    /// From 30 % to 70 % of VDD, or `None` if the line does not get there.
    rise_time: Option<f64>,
}

/// Simulates the block `Mcu` with `capacitance` on both lines of a bus, and with the pull-ups of a module
/// plugged into the board, if there are any.
fn release(bus: Bus, capacitance: &str, module_pull_up: Option<&str>) -> [Line; 2] {
    let mut c = CircuitBuilder::new();
    let mcu = c.instantiate_subcircuit(Named("mcu", Mcu));
    let supply = c.instantiate_part(Named("supply", IndependentSource::voltage(VDD)));
    c.connect(supply[IndependentSource::P], mcu.vdd);
    c.connect(supply[IndependentSource::N], mcu.gnd);
    c.label(mcu.gnd, NetLabel::global("GND"));

    // The weakest output that the specification allows: 0.4 V at 3 mA.
    let mut output = OutputCharacteristics::cmos(VDD);
    output.resistance = 0.4 / 3e-3;
    let sequence = DigitalSequence::new(Level::Low).at(RELEASE, Level::HiZ);
    let I2cPorts { sda, scl } = *bus(&mcu);
    for (name, line) in [("sda", sda), ("scl", scl)] {
        c.label(line, NetLabel::local(name));
        let driver = DigitalDriver::new(output.clone(), sequence.clone());
        let driver = c.instantiate_part(Named(&format!("driver_{name}"), driver));
        c.connect(driver[DigitalDriver::OUT], line);
        c.connect(driver[DigitalDriver::GND], mcu.gnd);
        let load = Capacitor0402::new(capacitance);
        let load = c.instantiate_part(Named(&format!("load_{name}"), load));
        c.connect(load.p1, line);
        c.connect(load.p2, mcu.gnd);
        if let Some(value) = module_pull_up {
            let resistor = Resistor0402::new(value);
            let resistor = c.instantiate_part(Named(&format!("module_{name}"), resistor));
            c.connect(resistor.p1, mcu.vdd);
            c.connect(resistor.p2, line);
        }
    }

    let netlist = c.build(&()).to_netlist().unwrap();
    let options = SpiceOptions::new().exclude_unsupported();
    let spice = netlist.to_spice_with(&options).unwrap();
    let excluded: Vec<_> = spice.excluded().iter().map(|part| &part.instance).collect();
    assert_eq!(excluded, NOT_SIMULATED);
    assert!(spice.warnings().is_empty(), "{:?}", spice.warnings());
    // The capacitors at the NFC pins have no DC path to GND without the microcontroller.
    let deck = spice.deck().options(SimOptions::new().rshunt(1e12));
    let probes = ["sda", "scl"].map(|name| deck.voltage(&format!("/{name}")).unwrap());
    let tran = Tran::new(5e-9, STOP)
        .with_max_step(5e-9)
        .probes(probes.clone());
    let simulation = deck.analysis(&tran).run().unwrap();
    let warnings = simulation.warnings();
    assert!(warnings.is_empty(), "{warnings:?}");
    let result = simulation.result(&tran).unwrap();
    probes.map(|probe| {
        let signal = result.signal(&probe).unwrap();
        Line {
            low: signal.value_at(RELEASE / 2.0).unwrap(),
            released: signal.final_value(),
            rise_time: signal.rise_time(Levels::absolute(0.3 * VDD, 0.7 * VDD)),
        }
    })
}

/// Fails unless both lines have good levels and rise within `limit`.
fn assert_rises_within(lines: &[Line; 2], limit: f64) {
    for line in lines {
        assert!(line.low < 0.4, "{line:?}");
        assert!(line.released > 0.95 * VDD, "{line:?}");
        assert!(line.rise_time.unwrap() < limit, "{line:?}");
    }
}

fn assert_too_slow(lines: &[Line; 2], limit: f64) {
    for line in lines {
        assert!(line.rise_time.unwrap() > limit, "{line:?}");
    }
}

/// Two devices with the 10 pF that the specification allows for a pin, and 10 pF for the trace.
#[test]
fn pmic_bus_is_fast_enough_for_400_khz() {
    assert_rises_within(&release(PMIC_BUS, "30p", None), FAST_MODE);
}

/// The limits of the 10 kΩ pull-ups: about 35 pF at 400 kHz and 118 pF at 100 kHz.
#[test]
fn capacitance_limits_of_the_pmic_bus() {
    assert_too_slow(&release(PMIC_BUS, "40p", None), FAST_MODE);
    assert_rises_within(&release(PMIC_BUS, "110p", None), STANDARD_MODE);
    assert_too_slow(&release(PMIC_BUS, "125p", None), STANDARD_MODE);
}

/// R2 and R3 are not mounted, so nothing on the board pulls the lines up.
#[test]
fn external_bus_stays_low_without_a_module() {
    for line in release(EXTERNAL_BUS, "100p", None) {
        assert!(line.released < 0.3 * VDD, "{line:?}");
        assert!(line.rise_time.is_none(), "{line:?}");
    }
}

/// With 100 pF for a cable and a module, pull-ups of 2.2 kΩ do for 400 kHz and those of 10 kΩ do not.
#[test]
fn external_bus_with_the_pull_ups_of_a_module() {
    assert_rises_within(&release(EXTERNAL_BUS, "100p", Some("2.2k")), FAST_MODE);
    let weak = release(EXTERNAL_BUS, "100p", Some("10k"));
    assert_too_slow(&weak, FAST_MODE);
    assert_rises_within(&weak, STANDARD_MODE);
}
