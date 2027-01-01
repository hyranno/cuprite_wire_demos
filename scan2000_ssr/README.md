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

The configuration of the FPGA is [another project](https://github.com/PatrickBaus/SCAN2000_iCE40_Firmware) (GPL-3.0) and not included.

## Where to look

| Part of the schematics | Code |
|---|---|
| the connector to the multimeter, the jumper for the type of the card, the buffers (U24) | [`src/slot.rs`](src/slot.rs) |
| the regulators for 3.3 V and 1.2 V | [`src/supply.rs`](src/supply.rs) |
| the FPGA (U25) and its flash memory | [`src/fpga.rs`](src/fpga.rs) |
| the relays and the terminals, on two sheets in the original | [`src/relays.rs`](src/relays.rs) |
| the wires between them | [`src/lib.rs`](src/lib.rs) |

[`src/parts.rs`](src/parts.rs) declares the part types, and [`src/signals.rs`](src/signals.rs) the signals that belong together. The
commands are in the [README of the repository](../README.md).

### How the channels are connected

The channels 1 to 10 meet on one bus, which is always at the terminals `Input`. The channels 11 to 20 meet on a second one, which
two more pairs of relays connect to `Input`, for 20 channels with two wires, or to `Sense`, for 10 channels with four. A channel is two
relays, one for each wire, on one pin of the FPGA.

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
