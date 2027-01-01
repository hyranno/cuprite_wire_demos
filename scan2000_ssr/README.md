# Scanner card with solid-state relays, in Rust

The [SCAN2000](https://github.com/PatrickBaus/SCAN2000) of Patrick Baus (Rev 2.0.3), rewritten with
[cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.13.0. It is a card for the slot of a bench multimeter, which connects one of 20
channels to its terminals. An FPGA takes the commands of the multimeter, and 44 solid-state relays replace the mechanical ones of the
card that the manufacturer made.

**This is an unofficial rewrite, not made or endorsed by Patrick Baus, nor by Keithley or Tektronix**, whose multimeters the original is for.
Nobody has built or measured a board from it. To make the card, use the original.

## What is the same, and what is not

All 157 parts in the netlist of the original are here, with the same references, values, footprints, flags, order numbers and connections.
There is no difference. CI compares the netlist with that of the original and fails at any.

[`differences.md`](differences.md) has what looked odd to us in the original and was kept. The most important: **R61 and R62 must not be mounted**
unless you measure currents with the channels 1 and 11, which they short. Only a text field says so, which KiCad does not know.

The configuration of the FPGA is [another project](https://github.com/PatrickBaus/SCAN2000_iCE40_Firmware) of the author (GPL-3.0). It is not included, but
a script downloads it, and [it runs here together with the circuit](#with-its-gateware).

## Where to look

| Part of the schematics | Code |
|---|---|
| the connector to the multimeter, the jumper for the type of the card, the buffers (U24) | [`src/slot.rs`](src/slot.rs) |
| the regulators for 3.3 V and 1.2 V | [`src/supply.rs`](src/supply.rs) |
| the FPGA (U25) and its flash memory | [`src/fpga.rs`](src/fpga.rs) |
| the relays and the terminals, on two sheets in the original | [`src/relays.rs`](src/relays.rs) |
| the wires between them | [`src/lib.rs`](src/lib.rs) |

[`src/parts.rs`](src/parts.rs) declares the part types, [`src/signals.rs`](src/signals.rs) the signals that belong together, and
[`models/parts.lib`](models/parts.lib) has the model of the relays for the simulations. The
commands are in the [README of the repository](../README.md).

### How the channels are connected

The channels 1 to 10 meet on one bus, which is always at the terminals `Input`. The channels 11 to 20 meet on a second one, which
two more pairs of relays connect to `Input`, for 20 channels with two wires, or to `Sense`, for 10 channels with four. A channel is two
relays, one for each wire, on one pin of the FPGA.

## Simulations

The tests in [`tests/`](tests/) simulate the relays with ngspice. **Nothing was measured.** We wrote the model of the relays from their
datasheet, for 25 °C. The FPGA is only a voltage with a resistance here.
`cargo test -p scan2000_ssr -- --nocapture` prints the values.

| | Here | To compare with |
|---|---|---|
| Current of an LED | 4.1 mA to 5.3 mA | 5 mA or more recommended |
| the same, with everything at the wrong end | 3.2 mA | 3 mA close any relay |
| Current of a pin of the FPGA | 8.2 mA to 10.5 mA, at most 12.8 mA | **8 mA, the highest that its datasheet has a voltage for** |
| Resistance of both wires, channels 1 to 10 | 1.8 Ω, at most 4 Ω | 5 Ω for each wire, which the author took from the manuals |
| the same, channels 11 to 20 with two wires | 3.6 Ω, at most 8 Ω | the same |
| Error of 100 Ω with four wires | 1 µΩ | |
| 100 V at nine open channels, 100 kΩ at the closed one | 2.4 mV, at most 59 mV | |
| 1 kHz at one open channel, 10 kΩ at the closed one | 0.7 % of it arrives | |
| Bandwidth of a channel with 100 kΩ | 1.6 kHz | |

The ranges of the first and the third row are for a pin of the FPGA without resistance, and for one that loses the 0.4 V at 8 mA that its
datasheet allows. It has no typical value.

- **A pin of the FPGA drives two LEDs, which is more than its datasheet describes.** Its table ends at 8 mA. That is not a maximum rating,
  and the relays have enough current to close in all cases that we tried. But how much voltage the pin loses there is not specified.
- **Two channels can be connected to each other while they are switched.** If one opens and another one closes at the same time, typical
  relays overlap by 0 µs to 19 µs, and a slow one (0.5 ms to open, the limit of the datasheet) by 0.4 ms. Only the four relays limit
  the current then: 2.5 V between two inputs without resistance make the 0.7 A that a relay stands, and 10 V make 2.8 A, more than
  the 2.1 A for a pulse. With one command to open and another one to close, at least 3.75 ms apart as the recordings of the DMM6500 suggest,
  there is no overlap. We do not know whether a multimeter ever does both in one. If it does, the gateware switches both at the
  same time (see below).
- Before the FPGA has its configuration, its pull-ups send up to 128 µA to each pair of LEDs. This is too little to close a typical relay. The
  datasheet of the relays does not exclude it if one of the two LEDs takes nearly everything.
- The leakage is the price of these relays, as the author writes in the schematic. It rises about tenfold from 25 °C to 70 °C (curve of the
  datasheet), which is not simulated.

## With its gateware

The FPGA of the card runs a [design in SystemVerilog](https://github.com/PatrickBaus/SCAN2000_iCE40_Firmware). Here it runs in the circuit, **without
a change**: Verilator makes a program of it, which ngspice calls (`Verilator` and `DCosim` of cuprite_wire). Its input is what real
multimeters sent: the author recorded their signals with an oscilloscope. They go through the connector and the buffers to the
gateware, whose outputs drive the relays. Each channel has a voltage of its own, so what arrives at the terminals tells which relays are closed.

| Scenario in [`tests/gateware/`](tests/gateware/main.rs) | What happens |
|---|---|
| recorded: a DMM6500 scans the channels 2 and 10 with four wires | They arrive at `Input`, with 12 and 20 at `Sense`. One is open 4 ms before the next one closes. |
| recorded: a DMM6500 closes 20, then 1, with two wires | Both arrive at `Input`, though they are on two buses. |
| recorded: the same for the card with 10 channels, then a Model 2002 that talks to other devices on the same wires | The channel stays closed. |
| each channel at the 2 MHz of the Model 2002 | The right one closes. We made these signals: the recording of the Model 2002 switches no channel. |
| one command opens a channel and closes another one | The gateware does both at the same time. |
| a second channel while one is closed | Refused, which the multimeter is not told. |
| back to two wires while a pair is closed | Refused too. The command has to open the pair as well, or come later. |
| **the channels 1 and 2, without `open all` first** | **Both close, and connect their inputs.** |

Another test compares the pins in the gateware with the nets of the board. [`differences.md`](differences.md#found-with-the-gateware)
has more about the last rows.

What this took, in lines with comments:

| Code | Lines |
|---|---|
| the gateware | 323 |
| **changed in it** | **0** |
| the gateware, the recordings and the commands as a part of the circuit ([`bench.rs`](tests/gateware/bench.rs)) | 487 |
| the download ([`fetch.py`](gateware/fetch.py), [`sources.toml`](gateware/sources.toml)) | 67 |

To run it, with Verilator (5.032 here). This downloads 30 MB, so `cargo test` leaves these tests out, and
[a workflow of its own](../.github/workflows/gateware.yml) runs them in CI. They take one to two minutes:

```sh
python3 scan2000_ssr/gateware/fetch.py          # writes to out/scan2000_ssr/
cargo test -p scan2000_ssr --test gateware -- --ignored --nocapture
```

What it does not show:

- Whether a real card answers in the same way. The recordings have only what the multimeters sent, not what a card did with it, so there is
  nothing to compare the outputs with. What the tests expect comes from the author's description of the signals.
- The FPGA before it has its configuration, and its delays. The gateware is simulated as the design says it, not as it was placed on the chip.
- The electrical side of the multimeter: 5 V logic is assumed, and its terminals have only 200 kΩ, so that they are soon empty after a
  channel opens.
- The oscillator stops here while no signal changes, and the gateware runs before the relays instead of together with them. Both
  make it faster. A short test without the two shortcuts has the same result.

## Schematic or code?

**The code was better for**

- what repeats. A pair of relays with its resistors is described once (`Switch`) and used 22 times. In the original each of the 44 relays is
  drawn, with its own wires and labels.
- the two banks. They have the same circuit, but the terminals of the second are on the other side of the relays. The author notes in
  the schematic that the sheet could not be used twice for this reason, and drew a second one. Here it is one `Bank` with a field
  that tells the side.
- the capacitors of the FPGA. The name of each says which pin it is for (`c_core_92`), as the placement on the board of the original
  shows. In the schematic they are in rows, away from the pins.

**The schematic was better for**

- the FPGA. Its symbol shows each pin with its name, next to the signal. In the code they are numbers in tables, which have to be read with the
  datasheet beside them, and 86 unused pins are a list of numbers. In the schematic they are crosses.
- the notes. The original explains on the sheet why these relays were chosen, and what the jumpers do, next to the parts.

## License

CERN-OHL-W-2.0, as the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, and what is not included.
