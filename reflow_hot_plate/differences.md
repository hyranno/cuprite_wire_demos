# Intended differences

The control board (123 parts), the front panel (17 parts) and the heatbed (6 parts) are equal to the original in references,
values, footprints, order numbers and connections. One flag differs, which does not change the circuit.

## Holes and fiducials in the BOM

The symbols of the mounting holes and the fiducials in KiCad's library are now marked to be left out of the BOM. The
original was drawn with older ones, and on its front panel H1 to H5 and FID1 to FID3 are in the BOM. The rewrite uses the
library as it is now. On the other two boards, the author has left them out too.

# Kept from the original

These looked odd to us. The rewrite has them as they are in the schematic. We reported them to the author, but for the first
two ([issue 1](https://github.com/ikajdan/reflow-hot-plate/issues/1), 2026-12-29). The issue has the current of the cold
heater too.

## The heater is not in the netlist

The heater is the trace of the heatbed between J1 and J2, 2.5 m long. The schematic draws it as a wire, so for KiCad the two
pads are one net without resistance. The rewrite has the same net on the heatbed alone. Where the three boards are
connected, this wire would short-circuit the 24 V to the switch of the heater, so there the heater is a part of its own, on
no board. The resistance is only in a note: 2.74 Ω cold and 4.81 Ω hot, for 5 A from 24 V. By this note the cold heater
takes 24 V / 2.74 Ω = 8.8 A, more than the 5 A of the supply that the README of the original names.

## The current of the power LED

A note next to D1 has `V_F = 2 V` and `I_F = 10 mA`. With R1 = 270 Ω at 3.3 V, 2 V leave 4.8 mA. The LED is less bright
than with 10 mA, and nothing else depends on it.

## The power of three resistors on the control board

These are calculated from the schematic, not measured. The resistors are 0603, and the original has no order
number for them. Usual ones of this size are for 0.1 W.

- R15 (2.2 kΩ) feeds the green LED D2 from 24 V, whenever the board is on. About 22 V across it make 10 mA and 0.22 W.
- R34 and R35 (1 kΩ each) are in series from 24 V to GND while the heater is on. About 12 V across each make 0.14 W, for as
  long as the heater is on. The simulation in `tests/heater.rs` has the same.

## The output range of the PT100 amplifier

A note next to the bridge has an output range of 0.063 V to 0.528 V for 108 Ω to 194 Ω. With the values in the schematic, a
bridge of 1 kΩ and 100 Ω at 3.3 V and a gain of 6, it is 0.13 V to 1.42 V. The firmware calculates with these values and
not with the note.

## The accuracy and the broken wires of the PT100

The README of the original has an accuracy of ±5 °C. By the simulation in `tests/pt100.rs`, resistors of 1 % in the bridge
and in the amplifier alone can make more than that, and the firmware may not notice a broken wire of the sensor. The README
has the values.

## Only one switch for the firmware

Q2 is the only part with which the firmware can switch the heater off; the power switch SW2 is moved by hand. If it fails as a short circuit, the firmware notices that the plate gets
too hot and has nothing to do about it (`shorted_mosfet` in `tests/closed_loop.rs`). The fuse F2 is for 10 A, more than the
heater takes.

## The offsets of the two sensors

The firmware adds 5 °C to the PT100 and takes 5 °C from the thermocouple, and stops when the two differ by more than 20 °C.
Half of this is used up by the offsets, so the tolerances of the resistors can stop a board without a fault
(`board_with_large_errors` in `tests/closed_loop.rs`).

## USB and the 5 V of the board

VBUS of the USB connector is connected to the +5 V through a ferrite bead only (FB2). With the 24 V and USB both plugged in,
nothing keeps the step-down converter from feeding the host, or the host from feeding the board.

# Not compared

The net classes of the control board, which are for the layout, are on the same nets as in the original. Their widths and
clearances are not in a netlist, and pcbnew does not take the classes from it either. Who lays out the board has to set both in the
project of KiCad. `cargo cuprite check-board` then finds the nets that do not have their class there.

| Class | Width | Clearance | Nets |
|---|---|---|---|
| `H_PWR` | 1.0 mm | 0.15 mm | +24V, and those from the jack through F2 to SW2 and from the heater to Q2 and D10 |
| `D_PWR` | 0.4 mm | 0.15 mm | +5V, +3.3V, and the input and the switched output of U2 |
| `USB_D` | 0.2 mm | 0.127 mm | the two data lines of USB, on both sides of their protection |

The links to the datasheets, which the original has at some parts, are not in the rewrite.

Some symbols are not those of the original, which the comparison does not look at: `NOTICE` has the list.
