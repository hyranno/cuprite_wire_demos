# Reflow hot plate, in Rust

The [reflow hot plate](https://github.com/ikajdan/reflow-hot-plate) of Ignacy Kajdan, a small heated plate with an
STM32 to solder boards, rewritten with [cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.11.0.

**This is an unofficial rewrite, not made or endorsed by Ignacy Kajdan.** Nobody has built or measured a board from it. To
make the hot plate, use the original.

The original has three boards:

| Board | Code | Parts |
|---|---|---|
| control board | [`src/control_board/`](src/control_board/), a file for each block | 123 |
| front panel | [`src/front_panel.rs`](src/front_panel.rs) | 17 |
| heatbed | [`src/heatbed.rs`](src/heatbed.rs) | 6 |

**It is not complete.** The circuits of all boards are written and connected to each other, but there are no simulations.

## What is the same, and what is not

The parts of the three boards have the same references, values, footprints, order numbers and connections as in the
original. [`differences.md`](differences.md) explains a flag that differs, and what looked odd to us in the original and was
kept. The netlist of each board is compared with that of its original, and any other difference is an error.

## The three boards together

In the original, each board is a KiCad project of its own, and nothing there checks the wires between them. Here
`hot_plate` in [`src/lib.rs`](src/lib.rs) connects them: the flat cable, which swaps its ends (contact 1 of the control
board is contact 10 of the front panel), and the two wires of the heater.

[`tests/hot_plate.rs`](tests/hot_plate.rs) runs ERC on all of it. The cable of the original is right. ERC finds a cable that
does not swap its ends (3.3 V on GND), two swapped wires and a broken one. It compares the names that the boards give to a
wire, so

- the five contacts behind the resistors of the control board have names here, which they have not in the original.
- the two wires of the I²C bus are always reported, as the original has `SCL` on one board and `LCD_SCL` on the other. The
  test expects these two and no more.

The heater is a part between the pads here, outside the boards. On the heatbed alone it is a wire, as in the original
([`differences.md`](differences.md)). The test checks that connecting the boards changes nothing else in them.

## Where to look

- `original/<board>/` has the schematic of the original.
- `boards/<board>/` has what belongs to one board: its netlist from the original, the snapshot of the rewrite, and
  `refs.toml`, the names in the code with the references of the original.
- [`src/parts.rs`](src/parts.rs) declares the part types, for all boards. Most are from KiCad's libraries; `symbols/` has the
  few symbols that KiCad has not.
- [`src/signals.rs`](src/signals.rs) has the groups of signals between the blocks of the control board.

The interfaces of the control board and the front panel have the contacts of the cable by number, so that they can be
connected like the real ones. The commands are in the [README of the repository](../README.md).

## License

MIT, as the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, and what is not included.
