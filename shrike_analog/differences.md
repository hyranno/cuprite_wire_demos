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
