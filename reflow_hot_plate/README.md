# Reflow hot plate, in Rust

The [reflow hot plate](https://github.com/ikajdan/reflow-hot-plate) of Ignacy Kajdan, a small heated plate with an
STM32 to solder boards, being rewritten with [cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.11.0.

**This is an unofficial rewrite, not made or endorsed by Ignacy Kajdan.** Nobody has built or measured a board from it. To
make the hot plate, use the original.

**It is not complete.** The original has three boards:

| Board | Code | State |
|---|---|---|
| front panel | [`src/front_panel.rs`](src/front_panel.rs) | the whole circuit |
| heatbed | [`src/heatbed.rs`](src/heatbed.rs) | the whole circuit |
| control board | | not written yet |

## What is the same, and what is not

The parts of the two boards have the same references, values, footprints, order numbers and connections as in the
original. [`differences.md`](differences.md) explains a flag that differs, and what looked odd to us in the original and was
kept. The netlist of each board is compared with that of its original, and any other difference is an error.

## Where to look

- `original/<board>/` has the schematic of the original.
- `boards/<board>/` has what belongs to one board: its netlist from the original, the snapshot of the rewrite, and
  `refs.toml`, the names in the code with the references of the original.
- [`src/parts.rs`](src/parts.rs) declares the part types, for all boards.

The interface of the front panel is the contacts of its cable by number, so that it can be connected to the control
board like the real one. The commands are in the [README of the repository](../README.md).

## License

MIT, as the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, and what is not included.
