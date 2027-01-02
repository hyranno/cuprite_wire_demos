# Delta-sigma converters around an FPGA, in Rust

The analog carrier board of the [Shrike Analyzer](https://github.com/gear2nd-droid/shrike_analyzer) by gear (rev 0.7), rewritten with
[cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.13.1. A Shrike Lite, a small module with an RP2040 and an FPGA, plugs into the
board, and the two together are a logic analyzer with 8 digital inputs, 8 digital outputs, two ADCs and two DACs.

**This is an unofficial rewrite, not made or endorsed by gear, nor by Vicharak, the maker of the Shrike Lite.**
Nobody has built or measured a board from it. To make one, use the original.

## What is the same, and what is not

All 81 parts of the original are here, 15 test points and 10 optional diodes included, with the same references, values, flags, makers, order numbers and
connections. 14 footprints have the names of KiCad's libraries, where the original has copies of them in a library of its own. CI compares the netlist
with that of the original and fails at any other difference. The notes in the fields of the parts, such as `Role`, are not compared: the names in the code
tell the function instead.

[`differences.md`](differences.md) has what looked odd to us in the original and was kept, such as a net class that the analog supply does not get.

The commands are in the [README of the repository](../README.md).

## Where to look

| Part of the schematic | Code |
|---|---|
| Shrike Lite (MOD1) | [`src/module.rs`](src/module.rs) |
| Analog, the ADCs | [`src/adc.rs`](src/adc.rs), used twice |
| Analog, the DACs | [`src/dac.rs`](src/dac.rs), used twice |
| Analog, the supply and the reference | [`src/supply.rs`](src/supply.rs) |
| Digital in, digital out, mode switch | [`src/digital.rs`](src/digital.rs) |
| Analog connector and jumpers, and how the blocks are connected | [`src/lib.rs`](src/lib.rs) |

[`models/parts.lib`](models/parts.lib) has the models for the simulations.
The names in the code tell the function of a part. [`refs.toml`](refs.toml) has the reference of each in the original.

## How it works

- **An ADC is half here and half in the FPGA.** The input and the FPGA each bring a current to a capacitor of 1 nF, through equal resistors. A comparator
  tells the FPGA whether the capacitor is below half of the supply, and the FPGA answers with a high or a low level three clocks of 20 ns later. So
  the capacitor stays near half of the supply, and the share of the time that the answer is low is the input voltage relative to the supply. The FPGA counts it
  and has a value every 20 µs, of which the firmware takes the mean of five.
- **A DAC** is a stream of pulses from the FPGA, a filter of 100 µs and a buffer.
- **The supply is the reference.** The FPGA switches its outputs to the supply, and the reference of the comparators is half of it. So the
  values are relative to the supply, and a calibration is needed for volts.
- **The digital inputs and outputs** go to the RP2040 through a resistor each, and have nothing to do with the FPGA.
- Two jumpers, open by default, connect each DAC to the ADC with the same number for the calibration.

## Simulations

The tests in [`tests/`](tests/) simulate the whole board with ngspice, with sources in place of the module. **Nothing was measured.** We wrote the
models from the datasheets, for 25 °C. The loops of the ADCs are not closed here: [the next section](#with-its-gateware) does that.
`cargo test -p shrike_analog -- --nocapture` prints the values.

| | Here | To compare with |
|---|---|---|
| DAC: ripple after the filter, for 6 codes | 0.33 mVpp to 0.65 mVpp | the same within 0.01 mV, by the formula of the author's [`dac_sim.py`](https://github.com/gear2nd-droid/shrike_analyzer/blob/c9a86685a58ce143cceabd1ecedade0fdc4a250e/hardware/ShrikeLite_Analog_2ch/tools/dac_sim.py) |
| the same at the output | 0.005 mVpp to 0.57 mVpp | not calculated by the author |
| DAC: bandwidth | 1.6 kHz | 1.6 kHz |
| DAC: a step of 2.9 V, to 1 % and to 0.8 mV | 0.46 ms, 0.82 ms | |
| DAC: nearest to the supplies | 2 mV, at most 25 mV | 25 mV |
| DAC: **falling edges of the FPGA 0.5 ns later than the rising ones** | **41 mV at 1.65 V**, 5 mV at 3.1 V | ±1 % allowed, which is 16.5 mV |
| ADC: bandwidth of the input | 15.9 kHz | 15.9 kHz |
| ADC: error by the clamp diode at 25 °C and 75 °C | 0.14 mV, 5.5 mV | |
| ADC: 5 V, 12 V and 24 V at the input | 0.13 mA, 0.8 mA and 2.0 mA into the supply | |
| ADC: -5 V and -20 V at the input | 0.4 mA and 1.9 mA | 2 mA, the maximum rating of the amplifier |
| Reference after power-on, to 0.1 % | 3.4 ms | |
| Current of the analog parts, when nothing switches | 0.65 mA | |

- **The DACs depend on the edges of the FPGA.** Each pulse of the same length is the same charge, but if the two edges have different delays, all pulses are
  longer or shorter. Near 1.65 V there are 25 million pulses in a second, near the ends few. So the error has the form of a triangle, which a calibration at two
  points does not remove. The model of the author has an ideal pin, and the datasheet of the FPGA does not give the difference, so we do not know how large it
  is. A difference of 0.2 ns takes the whole ±1 % at 1.65 V.
- The buffer removes most of the ripple, except for codes near the ends, whose pulses come rarely.
- An input above the supply is safe for the amplifier up to 24 V, the highest that we tried. But from about 11 V on, the current is more than the analog parts
  use, and the module has to use the rest. We did not try an input with a voltage while the module is off.
- There is no diode to the ground. Below 0 V the one inside the amplifier conducts.

## With its gateware

An ADC works only together with the FPGA. So another test puts the [design of the FPGA](original/gateware/), 375 lines of Verilog, in the place of the module,
**without a change**: Verilator makes a program of it, which ngspice calls at each edge of its 50 MHz (`Verilator` and `DCosim` of cuprite_wire). The comparators
of the board drive its inputs, and its outputs drive the board. The test talks to it over SPI as the RP2040 does, and reads the values of the ADCs there.

The author [predicts](https://github.com/gear2nd-droid/shrike_analyzer/blob/c9a86685a58ce143cceabd1ecedade0fdc4a250e/hardware/ShrikeLite_Analog_2ch/Bringup.md) the errors
before a calibration with the same Verilog and an ideal analog half, in Icarus Verilog. The whole board gives the same:

| Input | Author, comparator of 47 ns / 250 ns | Here |
|---|---|---|
| 0.5 V | +5 mV / +15 mV | +5.1 mV / +14.6 mV |
| 1.65 V | 0 mV / 0 mV | 0.0 mV / 0.0 mV |
| 2.8 V | -5 mV / -15 mV | -4.8 mV / -14.3 mV |
| Ripple at the integrator | 8.5 mVpp / 23 mVpp | 8.4 mVpp / 22.4 mVpp |

Then each thing that the prediction leaves out, alone, with 47 ns. The values are what it adds to the first column of the table above:

| | 0.5 V | 1.65 V | 2.8 V |
|---|---|---|---|
| **Supply of 3.2 V** instead of 3.3 V | +15.5 mV | +51.6 mV | **+87 mV** |
| **Offset of the comparator, 5 mV** (the maximum) | -10 mV | **-10 mV** | -10 mV |
| Offset of the amplifier, 4.5 mV (the maximum) | +4.4 mV | +4.7 mV | +4.5 mV |
| Pulses of the FPGA 0.5 ns longer, as above for the DACs | +1.9 mV | +3.8 mV | +1.9 mV |
| Upper resistor of the reference 0.1 % higher | +1.6 mV | +1.8 mV | +1.7 mV |
| Input resistor 0.1 % higher | +1.1 mV | 0 mV | -1.0 mV |
| Pins of the FPGA with 40 Ω | -1.0 mV | 0 mV | +1.0 mV |
| Another voltage at the other ADC | less than 0.1 mV | | |

- **The offset of the comparator counts twice.** The integrator is in the middle between the input and the feedback, so a reference that is 5 mV off is 10 mV at the
  input. The author adds the two offsets to about ±10 mV; here they are up to 14.5 mV. With the 15 mV of a comparator of 250 ns, that is nearly all of the ±30 mV that the author allows.
- **The supply matters most**, as it is the reference. Its tolerance in the notes of the author is ±3 %, which moves the value at 2.8 V by more than ±30 mV.
- **A calibration at two points removes nearly all of it.** With 250 ns, 3.2 V, both offsets and a wrong reference, the errors were 25 mV to 70 mV, and after a calibration
  at 0.5 V and 2.8 V less than 1 mV, as long as the supply stays the same.
- With the jumpers from the DACs to the ADCs closed, the errors of both add up. With pulses 0.5 ns longer, the ADC reads 47 mV too much at 1.65 V, of which 43 mV are those of the
  DAC. The check of the author after the assembly allows 100 mV.

To run it, with Verilator (5.032 here) in addition. `cargo test` leaves these tests out, as they take a minute on 20 processors and about ten on one.
[A workflow](../.github/workflows/gateware.yml) runs them in CI:

```sh
cargo test -p shrike_analog --test gateware -- --ignored --nocapture
```

What it does not show: noise, the ringing of fast edges, the current that the comparators take when they switch, and so a channel that disturbs the other one in
that way, or a supply with ripple. Each run has 8 to 14 frames of 20 µs, so there is no signal of 20 Hz or 500 Hz at an input either. The delays inside the FPGA are
not in the Verilog.

### Compared with the gateware of the scanner card

The [scanner card](../scan2000_ssr/README.md#with-its-gateware) of this repository runs the design of an FPGA too, also without a change in it. There the
FPGA only gives commands to relays. Here the circuit answers it.

| | This board | Scanner card |
|---|---|---|
| The design | 375 lines of Verilog | 323 lines of SystemVerilog |
| What goes back from the circuit to it | the comparators, which follow its own outputs | nothing |
| Its clock | 50 MHz, always on | 16 MHz, stopped while no signal changes |
| How it runs | together with the whole board | before the relays, which get its recorded outputs |
| Simulated time of a run | 0.16 ms to 0.28 ms, which are 8000 to 14 000 periods | some milliseconds, 80 000 periods in 5 ms |
| Lines to connect it and to read its values | 118 | 106, and 67 for the download |
| Lines for the signals that it gets | 44, one SPI frame that repeats | 138, commands and recordings |
| To compare with | what the author calculated | the author's description of the signals |
| Its pins compared with the board | by hand, see below | by a test |

- **The loop did not take more code.** The ports of the design are connected to nets in both, and ngspice calculates the two sides in turn at each edge. Nothing in the test
  says that there is a loop.
- **It took away the shortcuts.** The clock cannot stop, as the capacitor moves all the time, and the two halves cannot run one after the other. So the
  runs are short instead. That is possible because a value takes two frames of 20 µs, and because the test starts the capacitors near their final voltages.
- **The analog details count.** For the relays an edge of 20 ns is as good as any other one. Here 0.5 ns between the two edges is an error of some millivolts, so the test
  has the levels of the supply, the resistance and the edges of the pins.
- **No test checks the pins of the FPGA.** The assignment is only in the project file of the FPGA tool, which has positions on the chip instead of names of pins. We did not
  find a table of them, and left the file out because of the notice of the maker of the tool in it. The six analog ports are there in the same order as on the connector of
  the board, F8 to F13, which fits but is no proof.

## Schematic or code?

Here the original is code too: a [Python script](https://github.com/gear2nd-droid/shrike_analyzer/blob/c9a86685a58ce143cceabd1ecedade0fdc4a250e/hardware/ShrikeLite_Analog_2ch/tools/gen_kicad.py)
of 1154 lines writes the schematic. It has a table with the net of each pin, which takes about 130 lines with loops over the channels, and a function of about 290 lines
that places the symbols and draws the wires. Then it exports the netlist with KiCad and compares it with the table.

**The rewrite was better for**

- saying each connection once. The script has it in the table and again as drawn wires, and compares the two to find mistakes. Here it is only in the
  circuit. A misspelled node does not compile, and the pins are checked against the symbol and the footprint.
- one channel of an ADC as a thing of its own. `AdcChannel` has its parts, wires and test points in one place, and ERC checks it alone. The script has them in several loops,
  by kind of part.
- the two chips that the channels share. Each block places the units that it uses (`shared_part`, `place_unit`), and the supply block those with the supply pins.
- the directions of the pins of the module. They are those of its firmware and its FPGA, for ERC. In the original all pins of the module are passive.
- simulating what is built. The author wrote the analog parts again for each simulation, in
  [`tb_analog.v`](https://github.com/gear2nd-droid/shrike_analyzer/blob/c9a86685a58ce143cceabd1ecedade0fdc4a250e/fpga/sim/tb_analog.v), `loop_sim.py` and `dac_sim.py`, each with the
  values of the parts typed in again. `loop_sim.py` still counts in windows of 4096 clocks, which the design does not do any more. Here the tests use the circuit that makes the netlist, and a
  tolerance or an offset is one changed value of it.

**The script was better for**

- the schematic. It gives a real sheet, which people can read, print and open in KiCad, with notes next to the parts. The rewrite makes only
  automatic drawings. But every coordinate of that sheet is in the script, and that is twice as much code as the circuit.
- the board. Another script of 485 lines places the parts from the same table, and has the tracks drawn by an autorouter. The rewrite ends at the netlist.
- a quick and long simulation. The ideal analog half of `tb_analog.v` is about 20 lines and needs no model of a part. It runs 205 frames, with a sine of 500 Hz, where ours stop at 14.
- lists. One table there has the maker and the order numbers of all parts, which is easy to check against a shop. Here they are in several functions.

## License

CERN-OHL-S-2.0, as the hardware of the original ([`LICENSE`](LICENSE)). The unmodified design of the FPGA in [`original/gateware/`](original/gateware/) is
under MIT OR Apache-2.0. [`NOTICE`](NOTICE) lists the sources, and what is not included.
