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
models from the datasheets, for 25 °C. The loops of the ADCs are not closed: the FPGA is not simulated yet.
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

**The script was better for**

- the schematic. It gives a real sheet, which people can read, print and open in KiCad, with notes next to the parts. The rewrite makes only
  automatic drawings. But every coordinate of that sheet is in the script, and that is twice as much code as the circuit.
- lists. One table there has the maker and the order numbers of all parts, which is easy to check against a shop. Here they are in several functions.

## License

CERN-OHL-S-2.0, as the hardware of the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, and what is not included.
