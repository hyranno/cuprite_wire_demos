# BeoGram 4002 RIAA preamplifier, in Rust

The [RIAA preamplifier for the BeoGram 4002](https://github.com/leicht-io/BeoGram-4002-RIAA) of Christian Leicht, for a
turntable of Bang & Olufsen, rewritten with [cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.10.0.

**This is an unofficial rewrite, not made or endorsed by Christian Leicht or by Bang & Olufsen.** Nobody has built
or measured a board from it. The original is prototype v3, which its author had not built either at the
commit we used. To make the board, use the original, and read its safety notes.

## What is the same, and what is not

All 63 parts of the original are here, with the same references, values, footprints, flags, order numbers and
connections. Two parts have other pad numbers: a resistor that is turned around in one channel, and the relay, whose
footprint KiCad's library has renumbered. [`differences.md`](differences.md) explains both, and what looked odd to us in the
original and was kept. CI compares the netlist with that of the original and fails at any other difference.

## Where to look

| Part of the schematic | Code |
|---|---|
| the two channels | [`src/channel.rs`](src/channel.rs), once for both |
| the regulator | [`src/supply.rs`](src/supply.rs) |
| the mute relay and its delay | [`src/mute.rs`](src/mute.rs) |
| P8, P9 and P10 | [`src/connectors.rs`](src/connectors.rs) |
| the wires between them | [`src/lib.rs`](src/lib.rs) |

[`src/parts.rs`](src/parts.rs) declares the part types. The commands are in the [README of the repository](../README.md).

## Schematic or code?

**The code was better for**

- circuits that are there twice. The schematic has each channel drawn in full, and one resistor is turned around in
  the second. Here a change to a channel is made once.
- libraries that change. The code did not compile with the pad numbers of the old relay footprint, so the change in
  KiCad's library was found at once.

**The schematic was better for**

- notes next to the parts, such as where the ground wires of the pickup may join GND. The code has comments,
  but the place on the board matters here, and a reader of the drawing sees it sooner.

The drawings made from the code are easier to read than those of the [first demo](../royalblue54l_feather/): op-amps with
their feedback suit the automatic layout.

There are no simulations yet.

## License

CERN-OHL-S-2.0, as the original ([`LICENSE`](LICENSE)). It is strongly reciprocal: who passes on a changed version, or
products made from it, has to provide the source under the same licence. [`NOTICE`](NOTICE) lists the sources, and what is not included.
