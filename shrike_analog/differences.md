# Intended differences

All 81 parts of the original are here, equal in reference, value, flags, maker, order numbers and connections. One thing differs: the
library that 14 footprints are in. `refs.toml` lists them, and the comparison fails at any other difference.

## Library of the footprints

The original has a library of its own, `ShrikeAnalog`, with everything that the board uses. All its footprints but one are copies of those of KiCad: on
2027-01-02 they were the same, byte by byte, as those of KiCad 10.0.8. So the rewrite names the libraries of KiCad. The one of the module exists only in
the original, and has the same name here.

# Kept from the original

These looked odd to us, or need a word of explanation. The rewrite has them as they are in the schematic. Nothing was tried on a real board.

## The net class of the analog supply

The project file of the original gives the nets `+3V3`, `GND` and `3V3_A` the class `Power`, with tracks of 0.4 mm instead of 0.25 mm. The third
does not get it: it has a local label, so its full name is `/3V3_A`, which the pattern `3V3_A` does not match. All its tracks on the
board are 0.25 mm wide. It does no harm, as the two chips take less than 1 mA together when nothing switches. The rewrite gives the class to the other two nets only, as KiCad does.

## Two pins of the FPGA on two outputs

The Shrike Lite connects GPIO14 and GPIO15 of its RP2040, here the digital outputs 0 and 1, to the pins F18 and F17 of its FPGA. As the schematic says, the
FPGA has to leave these two as inputs. Its design does: it has no port there. Another design in the FPGA could drive against the RP2040.

## The overvoltage diodes lead to the supply of the module

A voltage at an ADC input above the supply goes through 10 kΩ and the diode D11 or D12 into +3V3, and the supply has to take that current. The [test
procedure](https://github.com/gear2nd-droid/shrike_analyzer/blob/c9a86685a58ce143cceabd1ecedade0fdc4a250e/hardware/ShrikeLite_Analog_2ch/Bringup.md)
says to power the module before the source of a signal.

## The current of the comparators

The [bring-up notes](https://github.com/gear2nd-droid/shrike_analyzer/blob/c9a86685a58ce143cceabd1ecedade0fdc4a250e/hardware/ShrikeLite_Analog_2ch/Bringup.md)
say that U1 typically takes 3.2 mA. The datasheet of the TLV3202 (SBOS561C) has 40 µA for each of its two comparators, and a graph with about 0.8 mA at 10 MHz. A
comment in `tools/loop_sim.py` tells that an earlier version had a faster comparator, the TLV3502, so the number may be from there.

## A document that is not there

The title block of the schematic refers to `Design_Review.md` for the assumptions and open items. The repository does not have this file.

## The errors of the ADCs before the calibration

The bring-up notes allow ±30 mV, and say that the offsets of the comparator and of U2 add up to about ±10 mV. In our simulation with the gateware
([`README.md`](README.md#with-its-gateware)) the offset of the comparator counts twice, because the integrator has half of the input and half of the feedback. With the maximum
of both datasheets, 5 mV and 4.5 mV, that is 14.5 mV.

The same notes accept a supply of 3.3 V ±3 %. The values are relative to the supply, so 3.2 V alone moves the value at 2.8 V by 87 mV. A good board can
fail the check of ±30 mV for this reason. The calibration removes both, if the supply is then the same.

We reported both to the author [on 2027-01-02](https://github.com/gear2nd-droid/shrike_analyzer/issues/3), and that the DACs depend on the difference between the two edges
of the FPGA ("Simulations" in the README).
