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

**It is not complete.** The circuits of all boards are written and connected to each other, and the analog parts of the
control board are simulated. The control of the temperature by the firmware is not.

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

## Simulations

The tests in [`tests/`](tests/) simulate the circuit of the PT100 and the switch of the heater with ngspice. **We measured
nothing**, and the original has no measurements to compare with. We wrote the models from the datasheets;
[`models/parts.lib`](models/parts.lib) says what they leave out, above all the heat.
`cargo test -p reflow_hot_plate --test pt100 --test heater -- --nocapture` prints the values.

### The PT100

[`tests/pt100.rs`](tests/pt100.rs) calculates the temperature from the voltage as the firmware does, but without the 5 °C
that it adds at the end (`RTD_OFFSET`). The sensor and the converter of the microcontroller are ideal.

| Temperature | Error with exact parts | 95 % of 200 random boards | Worst case |
|---|---|---|---|
| 25 °C | 0.0 °C | -5.1 °C to +5.3 °C | -10.0 °C to +10.5 °C |
| 150 °C | -0.3 °C | -7.4 °C to +7.4 °C | -16.0 °C to +16.4 °C |
| 235 °C | -0.4 °C | -9.7 °C to +9.5 °C | -20.3 °C to +20.7 °C |

- **The circuit is right, but its resistors of 1 % are not exact enough for ±5 °C**, the accuracy that the README of the
  original names. Each of the three in the bridge can move the reading by 3 °C to 6 °C. The 5 °C that the firmware
  adds are not needed with exact parts. They can only be right for the board (and the sensor) that they were found on, and
  another board needs its own value. The error also grows with the temperature, which one offset cannot correct. With
  resistors of 0.1 % the largest part left is the gain of the amplifier, up to 3 °C.
- The three wires work as intended: 1 Ω in each changes the reading by less than 1 °C.
- The filter has its two poles at 482 Hz, and -3 dB at 310 Hz. It lets the 100 Hz of the heater and the 50 Hz of the mains through
  (-0.4 dB and -0.1 dB). The firmware takes the average of 100 samples, which by its settings are 2.8 ms, less than a
  period of either.
- **A broken sensor may not be noticed.** The firmware takes a reading below 1 °C as an open sensor.
  - Wire 1 broken puts the output near 3.3 V, or 690 °C. This does not fit into the 16 bits of the firmware. If it keeps the
    lower ones, which C does not promise, it reads 35 °C to 55 °C.
  - Wire 2 or 3 broken, or a short circuit, puts the output near 0 V. It is noticed only if the amplifiers get below about
    6 mV; the datasheets promise 25 mV, which reads as 4 °C (9 °C with the offset).

  In these cases the firmware still has the thermocouple: it stops if the two differ by more than 20 °C, and otherwise
  uses the higher one.

### The switch of the heater

[`tests/heater.rs`](tests/heater.rs) compares every part with its maximum ratings (`ratings` in
[`src/parts.rs`](src/parts.rs)). The heater is cold (2.74 Ω) and always on, as when the plate starts to heat.

| Part | Quantity | Rating | Here |
|---|---|---|---|
| R34, R35 | power | 0.1 W (assumed: usual for 0603) | **0.14 W** |
| Q2 | current | 56 A, with the case at 100 °C | 8.7 A |
| Q2 | power | 110 W, with the case at 25 °C | 0.5 W |
| U8 | current of the LED | 50 mA | 13 mA to 20 mA |
| D9 | voltage | 100 V | 24 V |

- **R34 and R35 are the only parts over their rating**, if they are usual resistors: the original does not say which ones they
  are. The test accepts just these two.
- The optocoupler has no rank in its order number, so it may pass only 50 % of the current of its LED. The gate then gets 6.8 V
  instead of 11.9 V. This is still enough: Q2 has 0.11 V across it, also with the highest threshold.
- The heater goes on 2 µs after the pin and off 18 µs after it, of a period of 10 ms.
- While the microcontroller is in reset, its pull-up at PB4 cannot switch the heater on.
- The 8.7 A are more than the 5 A of the supply. The simulation has a supply that holds its 24 V.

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
