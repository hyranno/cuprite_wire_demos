//! The card with its gateware, in a multimeter that plays commands.
//!
//! The gateware, built by Verilator without a change, takes the place of the FPGA: it is connected to the nets of the board that its
//! pins are on, which the test `the_pins` checks. It runs behind the buffers of the card first ([`run_gateware`]), and then its outputs
//! drive the whole board ([`measure`]), which is much faster than both at once ([`run_all`]).

use std::{fs, path::PathBuf, sync::OnceLock};

use cuprite_wire::{
    circuit::{CircuitBuilder, Named, Node},
    naming::NetLabel,
    netlist::{DenyOptions, snapshot::PinRef},
    spice::{
        IndependentSource, SpiceDeck, SpiceOptions,
        analysis::{Probe, SweepResult, Tran},
        digital::{
            DigitalDriver, DigitalSequence, InputCharacteristics, Level, OutputCharacteristics,
        },
        measure::Signal,
        xspice::{DCosim, VerilatedModel, Verilator},
    },
};
use scan2000_ssr::{
    BoardPorts, signals,
    slot::{Buffers, Slot, SlotPorts},
};

use crate::common::{Error, PIN_OHMS, V3V3, ground, resistor, run, source};

/// Of the simulation of the gateware. Each edge of a signal is a step of its own.
const MAX_STEP: f64 = 20e-6;
/// Of the simulation of the relays, which take more than 100 µs.
const RELAY_STEP: f64 = 2e-6;
/// In series with the voltage at each channel.
const SOURCE_OHMS: f64 = 100.0;
/// The multimeter. A real one has 10 MΩ or more: then the capacitance of the open relays (110 pF each) keeps the voltage of a channel for
/// many milliseconds after it opened, and the test could not tell from it that the relays are open.
const METER_OHMS: f64 = 200e3;
/// The oscillator of the card.
const PERIOD: f64 = 1.0 / 16e6;
/// How long the oscillator goes on after a change at an input. The gateware needs about six periods to do all that a change causes.
const ACTIVE: f64 = 1e-6;
/// The oscillator is on for this time at the start, in which the gateware reads the jumper.
const START: f64 = 2e-6;

/// Assumed: the signals of the multimeter have 5 V, the supply of the card.
const V5: f64 = 5.0;

/// `fetch.py` writes there.
pub fn downloads() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../out/scan2000_ssr")
}

/// The unmodified gateware. It is built once.
fn gateware() -> &'static VerilatedModel {
    static MODEL: OnceLock<VerilatedModel> = OnceLock::new();
    MODEL.get_or_init(|| {
        let directory = downloads().join("gateware");
        let directory = directory
            .canonicalize()
            .expect("run scan2000_ssr/gateware/fetch.py first");
        Verilator::new([directory.join("scan2000.sv")])
            .arg("--top-module")
            .arg("scan2000")
            .arg(format!("-I{}", directory.display()))
            // `count_ones.sv` adds bits to an `int`, which Verilator warns of.
            .arg("-Wno-WIDTHEXPAND")
            .cache_dir(concat!(env!("CARGO_TARGET_TMPDIR"), "/verilator"))
            .build()
            .unwrap_or_else(|error| panic!("{error}"))
    })
}

/// The outputs of the gateware, which are nets of the board too.
pub fn output_names() -> Vec<String> {
    let channels = (1..=20).map(|channel| format!("CH{channel}"));
    let buses = ["Bus2_input_enable", "Bus2_sense_enable"].map(String::from);
    channels.chain(buses).collect()
}

/// The type of the card, which its jumpers tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// 10 channels: the channels 6 to 10 of the multimeter are the terminals 11 to 15.
    Ten,
    /// 20 channels.
    Twenty,
}

/// For the relay that connects the second bus to the terminals `Sense`.
pub const FOUR_WIRES: i8 = 21;

/// The coils of the card with 10 channels, from bit 0 on, as `doc/README.md` of the original tells: `n` closes the channel n, `-n`
/// opens it, and 0 is not connected.
const TEN: [i8; 24] = [
    -7, 8, -8, 9, -9, -10, 10, 0, -5, 5, 0, 21, -21, 6, -6, 7, 1, -1, 2, -2, 3, -3, 4, -4,
];

/// Likewise for 20 channels.
fn twenty() -> [i8; 48] {
    let mut coils = [0; 48];
    let relays = (11..=20).chain(1..=10).chain([FOUR_WIRES]);
    for (pair, relay) in coils.chunks_mut(2).zip(relays) {
        pair.copy_from_slice(&[-relay, relay]);
    }
    coils
}

/// What the multimeter sends.
#[derive(Debug, Clone)]
pub struct Commands {
    clk: DigitalSequence,
    strobe: DigitalSequence,
    data: DigitalSequence,
    end: f64,
}

impl Commands {
    /// Nothing for some time after the supply is on.
    pub fn new() -> Self {
        let low = || DigitalSequence::new(Level::Low);
        Commands {
            clk: low(),
            strobe: low(),
            data: low(),
            end: 10e-6,
        }
    }

    pub fn end(&self) -> f64 {
        self.end
    }

    pub fn wait(mut self, time: f64) -> Self {
        self.end += time;
        self
    }

    /// A recording of the original, in `recordings/`. After the 22 lines of its head, each line has a time, and the signals D7 to D0: D0 is CLK,
    /// D1 is STROBE, and D2 is DATA.
    pub fn recording(mut self, file: &str) -> Self {
        let path = downloads().join("recordings").join(file);
        let text = fs::read(&path).expect("run scan2000_ssr/gateware/fetch.py first");
        let text = String::from_utf8_lossy(&text);
        let mut start = None;
        let mut time = 0.0;
        for line in text.lines().skip(22) {
            let values: Vec<&str> = line.trim().split(',').collect();
            let Some(now) = values[0].parse::<f64>().ok() else {
                continue; // the names of the columns
            };
            time = now - *start.get_or_insert(now);
            for (signal, column) in [
                (&mut self.clk, 8),
                (&mut self.strobe, 7),
                (&mut self.data, 6),
            ] {
                signal.push(self.end + time, Level::from(values[column] == "1"));
            }
        }
        assert!(time > 1e-3, "{file} has no signals");
        self.end += time;
        self
    }

    /// A block that gives current to these coils, and the strobe.
    pub fn block(mut self, mode: Mode, coils: &[i8], frequency: f64) -> Self {
        let all = match mode {
            Mode::Ten => TEN.to_vec(),
            Mode::Twenty => twenty().to_vec(),
        };
        assert!(coils.iter().all(|coil| *coil != 0 && all.contains(coil)));
        let period = 1.0 / frequency;
        for coil in all.iter().rev() {
            self.data.push(self.end, Level::from(coils.contains(coil)));
            self.clk.push(self.end + period / 2.0, Level::High);
            self.clk.push(self.end + period, Level::Low);
            self.end += period;
        }
        self.data.push(self.end, Level::Low);
        self.strobe.push(self.end + period, Level::High);
        self.strobe.push(self.end + 3.0 * period, Level::Low);
        self.end += 4.0 * period;
        self
    }

    /// The oscillator of the card, only while there is something to do: it makes the simulation several times faster.
    fn clock(&self) -> DigitalSequence {
        let mut changes: Vec<f64> = [&self.clk, &self.strobe, &self.data]
            .iter()
            .flat_map(|signal| signal.events().iter().map(|(time, _)| *time))
            .collect();
        changes.sort_by(f64::total_cmp);
        let active = |time: f64| {
            let next = changes.partition_point(|change| *change <= time);
            time < START || (next > 0 && time - changes[next - 1] < ACTIVE)
        };
        self.oscillate(active)
    }

    /// The oscillator as it is.
    fn whole_clock(&self) -> DigitalSequence {
        self.oscillate(|_| true)
    }

    fn oscillate(&self, active: impl Fn(f64) -> bool) -> DigitalSequence {
        let mut clock = DigitalSequence::new(Level::Low);
        for cycle in 1..(self.end / PERIOD) as usize {
            let time = cycle as f64 * PERIOD;
            if active(time) {
                clock.push(time, Level::High);
                clock.push(time + PERIOD / 2.0, Level::Low);
            }
        }
        clock
    }
}

/// The outputs of the gateware, with their changes.
#[derive(Debug, Clone)]
pub struct Outputs(Vec<(String, DigitalSequence)>);

impl Outputs {
    /// Those that are high.
    pub fn high(&self, time: f64) -> Vec<&str> {
        let high = self.0.iter();
        let high = high.filter(|(_, output)| output.level_at(time) == Level::High);
        high.map(|(name, _)| name.as_str()).collect()
    }

    /// When an output changes, and to what.
    pub fn changes(&self, output: &str) -> &[(f64, Level)] {
        let (_, output) = self.0.iter().find(|(name, _)| name == output).unwrap();
        output.events()
    }
}

/// What the multimeter measures.
pub struct Measured {
    /// HI and LO of the terminals `Input` and `Sense`.
    terminals: [[Signal; 2]; 2],
}

impl Measured {
    /// The voltages at the terminals `Input` and `Sense`.
    pub fn at(&self, time: f64) -> [f64; 2] {
        let volts = |signal: &Signal| signal.value_at(time).unwrap();
        [0, 1].map(|i| volts(&self.terminals[i][0]) - volts(&self.terminals[i][1]))
    }
}

/// The gateware behind the connector and the buffers of the card.
pub fn run_gateware(mode: Mode, commands: &Commands) -> Result<Outputs, Error> {
    run_clocked(mode, commands, commands.clock())
}

/// The same with the oscillator always on, as it is on the card.
pub fn run_gateware_whole_clock(mode: Mode, commands: &Commands) -> Result<Outputs, Error> {
    run_clocked(mode, commands, commands.whole_clock())
}

fn run_clocked(mode: Mode, commands: &Commands, clock: DigitalSequence) -> Result<Outputs, Error> {
    let mut c = CircuitBuilder::new();
    let slot = c.instantiate_subcircuit(Named("slot", Slot));
    let buffers = c.instantiate_subcircuit(Named("buffers", Buffers));
    let gnd = slot.gnd;
    c.connect(buffers.gnd, gnd);
    c.connect(buffers.v5, slot.v5);
    c.connect(buffers.reset_n, slot.reset_n);
    c.connect_interface(&buffers.commands, &slot.commands);
    c.label(buffers.v3v3, NetLabel::global("+3V3"));
    label_commands(&mut c, &buffers.buffered);
    // The net goes to the FPGA, which is not there.
    resistor(&mut c, "no_reset", 1e6, buffers.creset_n, gnd);

    multimeter(&mut c, commands, &slot);
    supplies(&mut c, &[("+3V3", V3V3)], gnd);
    add_gateware(&mut c, mode, clock, gnd);
    for name in output_names() {
        let node = c.add_node();
        c.label(node, NetLabel::local(&name));
        resistor(&mut c, &format!("load_{name}"), 10e3, node, gnd);
    }
    ground(&mut c, gnd);

    let options = SpiceOptions::new().exclude_unsupported();
    let netlist = c.build(&()).to_netlist()?;
    let netlist = netlist.deny_warnings(&DenyOptions::default())?;
    let deck = netlist.to_spice_with(&options)?.deny_warnings()?.deck();
    let probes = output_probes(&deck)?;
    let tran = Tran::new(MAX_STEP, commands.end)
        .with_max_step(MAX_STEP)
        .probes(probes.iter().cloned());
    let result = run(deck.analysis(&tran))?.result(&tran)?;
    decode(&result, &probes)
}

/// The whole board with these outputs at the pins of the FPGA.
pub fn measure(outputs: &Outputs, end: f64) -> Result<Measured, Error> {
    let (mut c, ports) = scan2000_ssr::circuit();
    let gnd = ports.slot.gnd;
    for (name, sequence) in &outputs.0 {
        let node = c.add_node();
        c.label(node, NetLabel::local(name));
        drive(&mut c, name, &fpga_pin(), sequence.clone(), node, gnd);
    }
    for net in ["FPGA_CLK", "FPGA_DATA", "FPGA_STROBE"] {
        let node = c.add_node();
        c.label(node, NetLabel::local(net));
    }
    multimeter(&mut c, &Commands::new(), &ports.slot);
    Ok(run_board(c, &ports, end)?.1)
}

/// Both at once: the whole board with the gateware in it. Takes minutes for a recording.
pub fn run_all(mode: Mode, commands: &Commands) -> Result<(Outputs, Measured), Error> {
    let (mut c, ports) = scan2000_ssr::circuit();
    add_gateware(&mut c, mode, commands.clock(), ports.slot.gnd);
    multimeter(&mut c, commands, &ports.slot);
    run_board(c, &ports, commands.end)
}

/// The parts of the board that are left out, as they have no model. The gateware is in the place of the first three.
const WITHOUT_MODEL: [&str; 15] = [
    "/fpga/fpga",
    "/fpga/mode_jumper",
    "/fpga/oscillator",
    "/memory/flash",
    "/memory/header",
    "/slot/card_jumper",
    "/slot/connector",
    "/slot/tp_clk",
    "/slot/tp_data",
    "/slot/tp_gnd",
    "/slot/tp_strobe",
    "/supply/led",
    "/supply/regulator_1v2",
    "/supply/regulator_3v3",
    "/supply/tp_3v3",
];

/// Adds the supplies and a voltage at each channel to the board, n volts at the channel n, and runs it.
fn run_board(
    mut c: CircuitBuilder,
    ports: &BoardPorts,
    end: f64,
) -> Result<(Outputs, Measured), Error> {
    let gnd = ports.slot.gnd;
    supplies(&mut c, &[("+3V3", V3V3), ("+1V2", 1.2)], gnd);
    for (number, pair) in (1..).zip(&ports.channels) {
        let hi = c.add_node();
        let volts = IndependentSource::voltage(f64::from(number));
        source(&mut c, &format!("volts{number}"), volts, hi, pair.lo);
        resistor(&mut c, &format!("ohms{number}"), SOURCE_OHMS, hi, pair.hi);
        // So that no channel floats.
        resistor(&mut c, &format!("lo{number}"), 1e6, pair.lo, gnd);
    }
    for (name, pair) in [("input", &ports.input), ("sense", &ports.sense)] {
        resistor(
            &mut c,
            &format!("{name}_meter"),
            METER_OHMS,
            pair.hi,
            pair.lo,
        );
        resistor(&mut c, &format!("{name}_lo"), 1e3, pair.lo, gnd);
    }
    ground(&mut c, gnd);

    let netlist = c.build(&()).to_netlist()?;
    let netlist = netlist.deny_warnings(&DenyOptions::default())?;
    // Two nets have only capacitors without the parts that are left out. The FPGA connects the ground of its PLL to GND inside. The
    // other one is the filter of a regulator, whose voltage is of no interest here.
    let snapshot = netlist.snapshot();
    let mut options = SpiceOptions::new().exclude_unsupported();
    for (part, pin) in [("/fpga/fpga", "35"), ("/supply/regulator_3v3", "bypass")] {
        let net = snapshot.net_of(&PinRef::new(part, pin)).expect("a net");
        options = options.ground_net(net);
    }
    let netlist = netlist.to_spice_with(&options)?.deny_warnings()?;
    let excluded = netlist.excluded().iter();
    let excluded: Vec<&str> = excluded.map(|part| part.instance.as_str()).collect();
    assert_eq!(excluded, WITHOUT_MODEL);

    let deck = netlist.deck();
    let outputs = output_probes(&deck)?;
    let terminals = ["/OUT.HI", "/OUT.LO", "/Sense_HIGH", "/Sense_LOW"];
    let terminals = terminals.map(|net| deck.voltage(net).expect("a net of the board"));
    let tran = Tran::new(RELAY_STEP, end)
        .with_max_step(RELAY_STEP)
        .probes(outputs.iter().chain(&terminals).cloned());
    let result = run(deck.analysis(&tran))?.result(&tran)?;
    let signal = |i: usize| result.signal(&terminals[i]);
    let measured = Measured {
        terminals: [[signal(0)?, signal(1)?], [signal(2)?, signal(3)?]],
    };
    Ok((decode(&result, &outputs)?, measured))
}

/// A pin of the FPGA with its highest resistance. Its edges are slower than real ones, which nothing here depends on.
fn fpga_pin() -> OutputCharacteristics {
    OutputCharacteristics::cmos(V3V3)
        .with_resistance(PIN_OHMS)
        .with_edges(20e-9, 20e-9)
}

/// The gateware, at the nets that the pins of the FPGA are on.
fn add_gateware(c: &mut CircuitBuilder, mode: Mode, clock: DigitalSequence, gnd: Node) {
    let model = gateware().part(&InputCharacteristics::cmos(V3V3), &fpga_pin());
    let fpga = c.instantiate_part(Named("gateware", model));
    c.connect(fpga[DCosim::GND], gnd);
    label_commands(
        c,
        &signals::Commands {
            clk: fpga["CLK_DMM"],
            data: fpga["DATA_DMM"],
            strobe: fpga["STROBE_DMM"],
        },
    );
    for name in output_names() {
        c.label(fpga[name.as_str()], NetLabel::local(&name));
    }
    let logic = OutputCharacteristics::cmos(V3V3);
    // The jumper is closed for 10 channels. If it is open, the pull-up of the FPGA makes the pin high.
    let jumper = DigitalSequence::new(Level::from(mode == Mode::Twenty));
    drive(c, "clock", &logic, clock, fpga["CLK_SYS"], gnd);
    drive(c, "jumper", &logic, jumper, fpga["CH20_mode_enable"], gnd);
}

fn label_commands(c: &mut CircuitBuilder, commands: &signals::Commands) {
    let signals::Commands { clk, data, strobe } = *commands;
    for (node, net) in [
        (clk, "FPGA_CLK"),
        (data, "FPGA_DATA"),
        (strobe, "FPGA_STROBE"),
    ] {
        c.label(node, NetLabel::local(net));
    }
}

/// The signals and the supply of the multimeter.
fn multimeter(c: &mut CircuitBuilder, commands: &Commands, slot: &SlotPorts) {
    let logic = OutputCharacteristics::cmos(V5);
    for (name, sequence, node) in [
        ("clk", &commands.clk, slot.commands.clk),
        ("strobe", &commands.strobe, slot.commands.strobe),
        ("data", &commands.data, slot.commands.data),
    ] {
        drive(c, name, &logic, sequence.clone(), node, slot.gnd);
    }
    source(c, "v5", IndependentSource::voltage(V5), slot.v5, slot.gnd);
}

/// Voltages in place of the regulators.
fn supplies(c: &mut CircuitBuilder, supplies: &[(&str, f64)], gnd: Node) {
    for (net, volts) in supplies {
        let node = c.add_node();
        c.label(node, NetLabel::global(*net));
        let name = format!("supply_{volts}").replace('.', "_");
        source(c, &name, IndependentSource::voltage(*volts), node, gnd);
    }
}

#[track_caller]
fn drive(
    c: &mut CircuitBuilder,
    name: &str,
    output: &OutputCharacteristics,
    sequence: DigitalSequence,
    node: Node,
    gnd: Node,
) {
    let driver = DigitalDriver::new(output.clone(), sequence);
    let driver = c.instantiate_part(Named(&format!("drive_{name}"), driver));
    c.connect(driver.out, node);
    c.connect(driver.gnd, gnd);
}

fn output_probes(deck: &SpiceDeck) -> Result<Vec<Probe>, Error> {
    let names = output_names().into_iter();
    let probes = names.map(|name| deck.voltage(format!("/{name}")));
    Ok(probes.collect::<Result<_, _>>()?)
}

fn decode(result: &SweepResult, probes: &[Probe]) -> Result<Outputs, Error> {
    let decoder = InputCharacteristics::cmos(V3V3);
    let outputs = output_names().into_iter().zip(probes);
    let outputs =
        outputs.map(|(name, probe)| Ok((name, decoder.decode(result.scale(), result.get(probe)?))));
    Ok(Outputs(outputs.collect::<Result<_, Error>>()?))
}
