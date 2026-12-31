# Intended differences

The rewrite has all 172 parts of the netlist of the original, equal in reference, value, footprint, connections and the fields
for the bill of materials (`Manufacturer`, `PartNumber`, `Remarks`, `Config`), but for one flag. `refs.toml` lists it for each part.

## The holes and the fiducials are not in the bill of materials

MK1 to MK4 and FID1 to FID3 are marked as not in the bill of materials here. The symbols of KiCad 10 for them are. The file format of
the original has no such flag. The original leaves them out of its bill of materials too, by their field `Config`, `+info`.

# Kept from the original

These looked odd to us. The rewrite has them as they are in the schematic. We have not built the board, and have not
reported them to the author yet.

## Order numbers that do not fit their footprints

| Part | Order number | Its size | The footprint |
|---|---|---|---|
| C40, 1 µF 50 V | Yageo CC0805KKX7R9BB105 | 0805 | `C_0603_1608` |
| C41, 4.7 µF 25 V | Wurth Electronics 885012107018 | 0805 | `C_0603_1608` |
| RT1, 10 kΩ NTC | TDK NTCG163JF103FT1S | 0603, for the surface | `C_Disc_D3.8mm_W2.6mm_P2.50mm`, two holes |

Who orders by the bill of materials gets parts that do not fit on their pads. The sizes are from the listings of distributors; we did not look
at the datasheets.

## The value of C1 and C2

The schematic and the bill of materials have 560 µF (EKZN101ELL561MM25S), the board (`mppt-2420-hc.kicad_pcb`) 390 µF. The rewrite
follows the schematic. We do not know which one the prototypes have.

## The calculation at the comparator for short circuits

R49 and R50 divide the output of the current amplifier for the comparator COMP2, which compares with 1.202 V to 1.242 V. A note
in the schematic calculates "3.06 V", with 12 kΩ for R49. The schematic has 10 kΩ. With the 25 V/V of the amplifier and the shunt of 2 mΩ:

| R49 | Output of the amplifier, at 1.242 V | Current of the load |
|---|---|---|
| 12 kΩ (note) | 3.06 V | 61 A |
| 10 kΩ (schematic, bill of materials, board) | 2.76 V | 55 A |

The board trips earlier than the note says. The note itself says that the filter there is "still to be tuned".

## The footprint of R50

It is the one of a capacitor of the same size, `C_0603_1608`. Its resistor fits.

## The text for P1

The header has two pins. Its field `PartNumber` says "Pin header 1x5", as that of SWD1, which has five.

## The variant of R11

The parts of the CAN bus have `+can` in their field `Config`, but R11, the termination, does not. A board
without CAN gets R11 without its jumper JP1, where it does nothing.

## The alternative for L3

The remark names "Bourns SRR6045TA-470Y". The footprint is called `Bourns_SRN6045TA`, so SRN6045TA-470Y is most likely meant.

# Other symbols

The connections are compared by the numbers of the pads, so these do not show in the comparison:

- U4 has KiCad's symbol of the LMR16006Y-Q1, the automotive version, with the same pins.
- The symbols of U1, U3 and U5 are our own (`symbols/`): KiCad has none.
- The transistors, diodes, resistors and capacitors have the symbols of KiCad, and not those of the libraries of Libre Solar.

# Not in the netlist

- The net class `Power` (tracks of 0.4 mm, for `GND` and `+3V3`) is only in the file of the board, as usual for KiCad 5.
- The names of the nets are mostly those of the original. Nets of one block have the name of the block in front. The board calls 3.3 V
  `+3V3`, the converted schematics `+3.3V`.
