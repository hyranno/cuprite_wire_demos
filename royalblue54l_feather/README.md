# RoyalBlue54L Feather, in Rust

The [RoyalBlue54L Feather](https://github.com/LordsBoards/RoyalBlue54L-Feather-Hardware) of Lord's Boards, a board
with an nRF54L15 module, a battery charger and a debugger, rewritten with
[cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.10.0.

**This is an unofficial rewrite, not made or endorsed by Lord's Boards.** Nobody has built or measured a
board from it. To make the board, use the original.

## What is the same, and what is not

70 of the 71 parts of the original are here, with the same references, values, flags, order numbers and
connections. There are 3 intended differences: the logo is left out, and the USB connector has the footprint of
KiCad's library, which numbers the pads of the shield differently. CI compares the netlist with that of the original
and fails at any other difference.

We kept what looked odd to us in the original, and describe it in [`differences.md`](differences.md).
The names of the parts in the code and the division into blocks are our own.

## Where to look

| Original sheet | Code |
|---|---|
| nPM1300 | [`src/pmic.rs`](src/pmic.rs), and the USB connector in [`src/usb.rs`](src/usb.rs) |
| nRF54L15 | [`src/mcu.rs`](src/mcu.rs) |
| Debugger | [`src/debugger.rs`](src/debugger.rs) |
| Connectors | [`src/connectors.rs`](src/connectors.rs) |
| the wires between the sheets | [`src/lib.rs`](src/lib.rs) |

[`src/parts.rs`](src/parts.rs) declares the part types. The commands are in the [README of the repository](../README.md).

## Schematic or code?

This is the experience from one board, rewritten from a finished design. It says nothing about designing a new one.

**The schematic was better for**

- reading a circuit one does not know. The drawings made from the code are right, and since 0.10.0 they mark
  parts that are not mounted and pins left open. But the layout is automatic: bypass capacitors stand alone in a
  corner, and the parts of buck 2 are far apart. The original is much easier to follow (finding 18).
- showing which part belongs to which. A bypass capacitor is drawn next to its IC, while the netlist only says that
  it is between VDD and GND. We put one at the wrong IC at first, and neither ERC nor the comparison could tell
  (finding 11).

**The code was better for**

- testing a block alone. ERC runs on each block and on the whole board ([`tests/erc.rs`](tests/erc.rs)), and the
  accepted conflicts are allowed in the code for single pins, with the reason next to them. The project of the
  original turns the rule for conflicting pins off, so those conflicts are not visible there.
- simulating the circuit that goes on the board. [`tests/i2c.rs`](tests/i2c.rs) takes the block of the microcontroller
  as it is and checks the rise times of both I2C buses; it fails with 22 kΩ pull-ups instead of 10 kΩ. The
  capacitance of the buses is an assumption.
- reviewing a change. A changed value or a moved pin is a line in the diff of [`board.snapshot`](board.snapshot).
- connecting blocks. A group of signals, such as SPI ([`src/signals.rs`](src/signals.rs)), is connected as a whole, and
  a signal left out of it or a misspelled pin does not compile. (Buses were a weak point in 0.9.0, finding 13.)
- tables. The pins of the 45-pad module and of the headers are lists that can be read next to a datasheet.

**No difference any more:** the references of an existing board. The code numbers the parts itself, but takes those of
the original from a table, [`refs.toml`](refs.toml). In 0.9.0 it could not (finding 5).

The layout is KiCad's work in both cases: the netlist was imported into pcbnew 10, and
`cargo cuprite check-board` found all 70 footprints, their values and nets on the board. We did not lay it out.

[`findings.md`](findings.md) has all 18 findings about cuprite_wire 0.9.0, with workarounds.
Most of them are solved in 0.10.0.

## License

CERN-OHL-P-2.0, as the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, and the
footprints that are not included.
