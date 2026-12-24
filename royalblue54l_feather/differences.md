# Intended differences

The sheets `nPM1300` and `Debugger` are written: 42 parts. All are equal in value, flags, order number and
connections, and in footprint except for the USB connector.

## Footprint of the USB connector

J3 has a footprint of `marbastlib` in the original. The rewrite uses the one of the same name in KiCad's
library, for the same connector (HRO TYPE-C-31-M-12). The pads of the shield are numbered `SH` there and `S1`
in the original. The comparison takes them for the same pad, so its connection is checked. The dimensions
of the pads have not been compared.

# Kept from the original

## Outputs of unused regulators

The original ties the output of the unused buck 1 (`VOUT1`) to `VSYS`, which is an output too, and the
outputs of both unused load switches to GND. ERC reports them as conflicting outputs; KiCad does as
well once `pin_to_pin` is turned on, which the original project sets to "ignore". This may be what the
datasheet asks for with unused regulators, but we have not confirmed it. The rewrite keeps the
connections, and `tests/erc.rs` lists the violations.

## A resistor across the supply of the debugger

R1 (100 kΩ) is between `nRF52_VDD` and GND, where it only draws a small current. The
output enable of the level shifter (U6) is tied to `nRF52_VDD` directly. R1 may have been meant as the
pull-down of that pin, but this is a guess.

## Test point on one CC line only

TP6 is on `USB.CC2`; `USB.CC1` has none.
