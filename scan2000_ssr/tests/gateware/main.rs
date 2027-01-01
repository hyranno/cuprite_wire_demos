//! The original gateware, without a change, on the card: it gets what multimeters sent to the author's cards, and the test looks at what
//! arrives at the terminals. At the channel n are n volts.
//!
//! The gateware (GPL-3.0) and the recordings are not in this repository. What is expected comes from the description of the
//! signals by the author (`doc/README.md` of the original), not from the gateware. The README has the commands.

#[path = "../common/mod.rs"]
mod common;

mod bench;

use std::fs;

use bench::{
    Commands, FOUR_WIRES, Measured, Mode, Outputs, downloads, measure, output_names, run_all,
    run_gateware, run_gateware_whole_clock,
};
use common::assert_close;
use cuprite_wire::{netlist::snapshot::PinRef, spice::digital::Level};

const CLOSE_1: &str = "SCAN2000-20/data/DMM6500-SCAN2000-20_close_CH1.csv";
const CLOSE_20: &str = "SCAN2000-20/data/DMM6500-SCAN2000-20_close_CH20.csv";
const CLOSE_2_4W: &str = "SCAN2000-20/data/DMM6500-SCAN2000-20_close_CH2_4W.csv";
/// It has only the command that opens channel 2, in spite of its name.
const OPEN_2_4W: &str = "SCAN2000-20/data/DMM6500-SCAN2000-20_open_CH2_4W_close_CH10_4W.csv";
const CLOSE_10_4W: &str = "SCAN2000-20/data/DMM6500-SCAN2000-20_close_CH10_4W.csv";
const OPEN_ALL: &str = "SCAN2000-20/data/DMM6500-SCAN2000-20_open_all.csv";
/// With the protocol for 10 channels.
const TEN_CLOSE_1: &str = "SCAN2000/data/DMM6500-SCAN2000_close_CH1.csv";
const TEN_OPEN_ALL: &str = "SCAN2000/data/DMM6500-SCAN2000_open_all.csv";
/// A Model 2002 that also talks to other devices on the same wires. Its only command gives current to no coil.
const TEN_OTHER_DEVICES: &str = "SCAN2000/data/K2002-SCAN2000_commands_and_second_transmitter.csv";

/// The clock of the Model 2002.
const FAST: f64 = 2e6;

/// Less than the lowest voltage of a channel, and more than what leaks.
const NOTHING: f64 = 0.1;

fn assert_measured(measured: &Measured, time: f64, input: f64, sense: f64) {
    let volts = measured.at(time);
    println!(
        "{:.2} ms: Input {:.3} V, Sense {:.3} V",
        time * 1e3,
        volts[0],
        volts[1]
    );
    for (terminals, volts, expected) in [("Input", volts[0], input), ("Sense", volts[1], sense)] {
        assert_close(terminals, volts, expected, NOTHING);
    }
}

/// Plays recordings one after the other, and compares what the multimeter measures after each of them: `Input`, and `Sense`.
fn play(mode: Mode, recordings: &[(&str, f64, f64)]) -> Outputs {
    let mut commands = Commands::new();
    let mut ends = Vec::new();
    for (file, ..) in recordings {
        commands = commands.recording(file);
        ends.push(commands.end());
    }
    let outputs = run_gateware(mode, &commands).unwrap();
    let measured = measure(&outputs, commands.end()).unwrap();
    for ((file, input, sense), end) in recordings.iter().zip(ends) {
        // Before the next recording begins.
        let time = end - 10e-6;
        println!("{file}: {:?}", outputs.high(time));
        assert_measured(&measured, time, *input, *sense);
    }
    outputs
}

/// The FPGA has each signal at the pin that is connected to the net of this name on the board.
#[test]
#[ignore = "needs the gateware: see the README"]
fn the_pins() {
    let constraints = downloads().join("gateware/scan2000.pcf");
    let constraints = fs::read_to_string(constraints).expect("run gateware/fetch.py first");
    let netlist = scan2000_ssr::board().to_netlist().unwrap().snapshot();
    let net = |part: &str, pin: &str| {
        let pin = PinRef::new(part, pin);
        netlist.net_of(&pin).expect("a connected pin").to_string()
    };
    let mut count = 0;
    for line in constraints
        .lines()
        .filter(|line| line.starts_with("set_io"))
    {
        // `set_io CH1 94`, with options in between.
        let words: Vec<&str> = line.split_whitespace().collect();
        let [.., signal, pin] = words[..] else {
            panic!("{line}");
        };
        let expected = match signal {
            "CLK_DMM" => "/FPGA_CLK".into(),
            "DATA_DMM" => "/FPGA_DATA".into(),
            "STROBE_DMM" => "/FPGA_STROBE".into(),
            "CLK_SYS" => net("/fpga/oscillator", "out"),
            "CH20_mode_enable" => net("/fpga/mode_jumper", "2"),
            output => format!("/{output}"),
        };
        assert_eq!(net("/fpga/fpga", pin), expected, "{line}");
        count += 1;
    }
    assert_eq!(count, output_names().len() + 5);
}

/// A DMM6500 scans two channels with four wires: the source on `Input`, and the sense wires, ten channels further, on `Sense`.
#[test]
#[ignore = "needs the gateware: see the README"]
fn recorded_scan_with_four_wires() {
    let outputs = play(
        Mode::Twenty,
        &[
            (OPEN_ALL, 0.0, 0.0),
            (CLOSE_2_4W, 2.0, 12.0),
            (OPEN_2_4W, 0.0, 0.0),
            (CLOSE_10_4W, 10.0, 20.0),
        ],
    );
    // One is open long before the other one closes.
    let opened = outputs.changes("CH2").last().unwrap().0;
    let closed = outputs.changes("CH10")[0].0;
    assert!(closed - opened > 3.75e-3, "{opened} {closed}");
}

/// Two wires: both banks go to `Input`.
#[test]
#[ignore = "needs the gateware: see the README"]
fn recorded_two_wires() {
    let recordings = [
        (OPEN_ALL, 0.0, 0.0),
        (CLOSE_20, 20.0, 0.0),
        (OPEN_ALL, 0.0, 0.0),
        (CLOSE_1, 1.0, 0.0),
    ];
    play(Mode::Twenty, &recordings);
}

/// The relay between the second bank and `Input` is not closed after the start, until a command tells for two or four wires. So the channels
/// 11 to 20 need such a command first, which `open all` of the multimeter has.
#[test]
#[ignore = "needs the gateware: see the README"]
fn recorded_without_open_all() {
    let outputs = play(Mode::Twenty, &[(CLOSE_20, 0.0, 0.0)]);
    assert_eq!(outputs.high(4e-3), ["CH20"]);
}

/// The card with 10 channels. What the Model 2002 sends to other devices changes nothing.
#[test]
#[ignore = "needs the gateware: see the README"]
fn recorded_ten_channels() {
    let outputs = play(
        Mode::Ten,
        &[
            (TEN_OPEN_ALL, 0.0, 0.0),
            (TEN_CLOSE_1, 1.0, 0.0),
            (TEN_OTHER_DEVICES, 1.0, 0.0),
            (TEN_OPEN_ALL, 0.0, 0.0),
        ],
    );
    let levels = outputs.changes("CH1").iter().map(|(_, level)| *level);
    assert_eq!(levels.collect::<Vec<_>>(), [Level::High, Level::Low]);
}

/// Each coil, at the 2 MHz of the Model 2002, of which there is no recording that switches a channel. One command closes a channel and opens the
/// one before.
#[test]
#[ignore = "needs the gateware: see the README"]
fn every_channel_at_2_mhz() {
    for (mode, count) in [(Mode::Ten, 10), (Mode::Twenty, 20)] {
        // Two wires. Only then do both banks count as one.
        let mut commands = Commands::new().block(mode, &[-FOUR_WIRES], FAST);
        let mut ends = Vec::new();
        for channel in 1..=count {
            let before = if channel == 1 { count } else { channel - 1 };
            commands = commands.block(mode, &[channel, -before], FAST).wait(2e-6);
            ends.push(commands.end() - 0.1e-6);
        }
        let outputs = run_gateware(mode, &commands).unwrap();
        for (channel, end) in (1..=count).zip(ends) {
            // With the 10 channels, the channels 6 to 10 are at the terminals 11 to 15.
            let second_bank = match mode {
                Mode::Ten => channel > 5,
                Mode::Twenty => channel > 10,
            };
            let shift = if mode == Mode::Ten && second_bank {
                5
            } else {
                0
            };
            let mut expected = vec![format!("CH{}", channel + shift)];
            if second_bank {
                expected.push("Bus2_input_enable".into());
            }
            assert_eq!(outputs.high(end), expected, "{mode:?} {channel}");
        }
    }
}

/// Opening one channel and closing another one with the same command does both at the same time. `tests/switching.rs` shows what
/// the relays make of it.
#[test]
#[ignore = "needs the gateware: see the README"]
fn both_in_one_command() {
    let mode = Mode::Twenty;
    let commands = Commands::new()
        .block(mode, &[-FOUR_WIRES, 1], FAST)
        .wait(5e-6)
        .block(mode, &[-1, 2], FAST)
        .wait(5e-6);
    let outputs = run_gateware(mode, &commands).unwrap();
    let opened = outputs.changes("CH1").last().unwrap();
    let closed = outputs.changes("CH2").last().unwrap();
    assert_eq!((opened.1, closed.1), (Level::Low, Level::High));
    assert_close("difference", closed.0, opened.0, 50e-9);
}

/// The outputs and the voltages after each of these commands, without a pause for the relays to settle but for the last one.
fn after_each(mode: Mode, blocks: &[&[i8]]) -> (Vec<Vec<String>>, [f64; 2]) {
    let mut commands = Commands::new();
    let mut ends = Vec::new();
    for coils in blocks {
        commands = commands.block(mode, coils, FAST).wait(5e-6);
        ends.push(commands.end() - 1e-6);
    }
    let commands = commands.wait(2e-3);
    let outputs = run_gateware(mode, &commands).unwrap();
    let measured = measure(&outputs, commands.end()).unwrap();
    let high = |end: &f64| outputs.high(*end).into_iter().map(String::from).collect();
    let high: Vec<Vec<String>> = ends.iter().map(high).collect();
    let volts = measured.at(commands.end() - 10e-6);
    println!("{high:?} {volts:?}");
    (high, volts)
}

/// The gateware refuses a command that would connect two channels to each other. The card does not tell the multimeter.
#[test]
#[ignore = "needs the gateware: see the README"]
fn a_second_channel_is_refused() {
    // Two wires. 12 is on the other bus.
    for second in [2, 12] {
        let (high, _) = after_each(Mode::Twenty, &[&[-FOUR_WIRES], &[1], &[second]]);
        assert_eq!(high[1..], [["CH1"], ["CH1"]]);
    }
    // Four wires.
    let (high, [input, sense]) = after_each(Mode::Twenty, &[&[FOUR_WIRES, 1, 11], &[2, 12]]);
    assert_eq!(high[0], ["CH1", "CH11", "Bus2_sense_enable"]);
    assert_eq!(high[1], high[0]);
    assert_close("Input", input, 1.0, NOTHING);
    assert_close("Sense", sense, 11.0, NOTHING);
}

/// From four wires to two while a pair is closed is refused too, as the pair would be connected. It has to be opened first, or with the same
/// command. If the multimeter does not, and does not repeat the command, the second bank stays at `Sense`.
#[test]
#[ignore = "needs the gateware: see the README"]
fn two_wires_while_a_pair_is_closed() {
    let pair: &[i8] = &[FOUR_WIRES, 1, 11];
    let (high, [input, sense]) =
        after_each(Mode::Twenty, &[pair, &[-FOUR_WIRES], &[-1, -11], &[20]]);
    assert_eq!(high[1], ["CH1", "CH11", "Bus2_sense_enable"]);
    assert_eq!(high[3], ["CH20", "Bus2_sense_enable"]);
    assert_close("Input", input, 0.0, NOTHING);
    assert_close("Sense", sense, 20.0, NOTHING);

    let (high, [input, _]) = after_each(Mode::Twenty, &[pair, &[-FOUR_WIRES, -1, -11], &[20]]);
    assert_eq!(high[2], ["CH20", "Bus2_input_enable"]);
    assert_close("Input", input, 20.0, NOTHING);
}

/// After the start, until the first command for two or four wires, the gateware does not check the channels 1 to 10: it connects two of them. It
/// checks the channels 11 to 20.
#[test]
#[ignore = "needs the gateware: see the README"]
fn two_channels_before_the_first_command_for_the_wires() {
    for mode in [Mode::Ten, Mode::Twenty] {
        let (high, [input, _]) = after_each(mode, &[&[1], &[2]]);
        assert_eq!(high[1], ["CH1", "CH2"], "{mode:?}");
        // The mean of 1 V and 2 V: a current flows from one input to the other.
        assert_close("Input", input, 1.5, NOTHING);
    }

    let (high, _) = after_each(Mode::Twenty, &[&[11], &[12]]);
    assert_eq!(high[1], ["CH11"]);
}

/// The two shortcuts of the other tests change nothing: the oscillator that stops while nothing happens, and the gateware that runs before the
/// relays instead of together with them.
#[test]
#[ignore = "needs the gateware: see the README"]
fn all_at_once() {
    let mode = Mode::Twenty;
    let commands = Commands::new()
        .block(mode, &[FOUR_WIRES, 3, 13], FAST)
        .wait(60e-6)
        .block(mode, &[], FAST)
        .wait(5e-6);
    let steps = run_gateware(mode, &commands).unwrap();
    let whole_clock = run_gateware_whole_clock(mode, &commands).unwrap();
    let commands = commands.wait(1e-3);
    let (together, measured) = run_all(mode, &commands).unwrap();
    for name in output_names() {
        let expected = steps.changes(&name);
        for other in [&whole_clock, &together] {
            let changes = other.changes(&name);
            assert_eq!(changes.len(), expected.len(), "{name}");
            for (change, expected) in changes.iter().zip(expected) {
                assert_eq!(change.1, expected.1, "{name}");
                // A clock period.
                assert_close(&name, change.0, expected.0, 63e-9);
            }
        }
    }
    let separate = measure(&steps, commands.end()).unwrap();
    for time in [0.15e-3, 0.2e-3, 0.3e-3, 1e-3] {
        let [input, sense] = separate.at(time);
        println!("{input} {sense} {:?}", measured.at(time));
        for (volts, expected) in measured.at(time).into_iter().zip([input, sense]) {
            assert_close("voltage", volts, expected, 10e-3);
        }
    }
    assert_measured(&measured, 1e-3, 3.0, 13.0);
}
