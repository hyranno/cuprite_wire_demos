# BeoGram 4002 RIAA preamplifier, in Rust

The [RIAA preamplifier for the BeoGram 4002](https://github.com/leicht-io/BeoGram-4002-RIAA) of Christian Leicht, for a
turntable of Bang & Olufsen, rewritten with [cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.13.0.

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

[`src/parts.rs`](src/parts.rs) declares the part types, and [`models/parts.lib`](models/parts.lib) has the models for the
simulations. The commands are in the [README of the repository](../README.md).

## Simulations

The tests in [`tests/`](tests/) simulate the blocks of the board with ngspice, and compare them with the
[design notes](https://github.com/leicht-io/BeoGram-4002-RIAA/blob/dc549af48f2e205ba954092f3554c82db9387330/docs/design-notes.md)
of the author, which are calculated or simulated as well. **Nothing here was measured.** We wrote the models from the
datasheets; `models/parts.lib` says what they leave out, such as the distortion of the op-amps.
`cargo test -p beogram_riaa -- --nocapture` prints the values.

| | Author | Here |
|---|---|---|
| Gain at 1 kHz | 38 dB | 38.3 dB |
| From the RIAA curve at 20 Hz | -0.63 dB | -0.63 dB |
| From the RIAA curve, 50 Hz to 20 kHz | within ±0.1 dB | within ±0.1 dB |
| The same with the tolerances of the parts | not given | within ±0.5 dB at worst, ±0.35 dB for 95 % of the channels |
| Regulated supply | 20.8 V | 21.1 V (19.8 V to 22.4 V) |
| Ripple, regulated supply to output, 50 Hz | -32 dB | -34 dB |
| Ripple, regulated supply to output, 100 Hz | -42 dB | -43 dB |
| Ripple, 30 V to output, 100 Hz | not given | -121 dB |
| Noise at the output, 20 Hz to 20 kHz | not measured yet | 102 µV |
| Signal to noise, unweighted, for 2.5 mV and 5 mV of the pickup | not given | 66 dB and 72 dB |
| Mute delay, trimmer at its ends | about 1 s and 8 s | 0.6 s and 7.7 s (6.2 s to 9.3 s) |
| Mute after `RELAY_ON` goes low | immediately | 2 ms, the movement of the relay |

Where the two differ, or the notes of the author do not have it:

- **After power-on there is no sound for about 17 s.** C103 and C203 (220 µF) get their 10 V through 105 kΩ only, and
  the first stage stays at its upper limit until then. The output then jumps by several volts. The longest mute delay
  is shorter, so a record started right after the turntable gets its power would have both. It does
  not matter if the 30 V are there long before; we do not know when the turntable switches them on.
- The supply is 0.2 V higher than calculated, from the current of the adjust pin of the LM317 (50 µA) in R19. It does
  not matter to the circuit.
- The lowest input of the regulator is 23 V in the notes. onsemi specifies the regulation from 3 V between
  input and output on, which is 24.1 V here. A real one may do with less.
- The coil of the relay gets 20.3 V. The author has 18 V as the voltage at which it operates; the
  [datasheet we found](https://sy-dep-epc-lpc.web.cern.ch/components/datasheets/epc-lpc%20(converters)/G6K%20-%20SMD%20Relay%20-%20OMRON.pdf),
  an old one, has 80 % of 24 V, 19.2 V, at 23 °C. That is still enough, but with a margin of 6 % and not 13 %.
- The author does not say which pickup the ripple is for. We took 500 Ω and 500 mH, which may be the difference of 2 dB.
- The noise is for the same pickup. 2.5 mV is the least that the author gives for the MMC pickups of Bang & Olufsen, and
  5 mV a typical value for others. Of the noise power at the output, 76 % comes from the op-amps, 14 % from the 47 kΩ
  that load the pickup (R103, R203), 5 % from the 590 Ω of the first stage (R104, R204), and 5 % from the resistance of
  the pickup. Above some kHz, the 47 kΩ make most of it, as the inductance no longer shorts them. The supply has no
  noise here, and the resistors only their thermal noise.

The film capacitors of 5 % (C102, C105) are most of the deviation: C105 alone makes ±0.3 dB at 10 kHz.

## Schematic or code?

**The code was better for**

- circuits that are there twice. The schematic has each channel drawn in full, and one resistor is turned around in
  the second. Here a change to a channel is made once.
- libraries that change. The code did not compile with the pad numbers of the old relay footprint, so the change in
  KiCad's library was found at once.
- checking the design. The tests simulate the same description that makes the netlist, so the values cannot differ from
  those of the board. The author keeps the values a second time, in a script.

**The schematic was better for**

- notes next to the parts, such as where the ground wires of the pickup may join GND. The code has comments,
  but the place on the board matters here, and a reader of the drawing sees it sooner.

The drawings made from the code are easier to read than those of the [first demo](../royalblue54l_feather/): op-amps with
their feedback suit the automatic layout.

## License

CERN-OHL-S-2.0, as the original ([`LICENSE`](LICENSE)). It is strongly reciprocal: who passes on a changed version, or
products made from it, has to provide the source under the same licence. [`NOTICE`](NOTICE) lists the sources, and what is not included.
