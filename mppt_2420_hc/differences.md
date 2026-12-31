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

# Found by the simulations

The tests in [`tests/`](tests/) have these, with typical parts at 25 °C unless noted. Nothing was measured on a board, and they have not been reported
to the author yet. The circuit is as in the original.

## The ripple current of C1 and C2

The two capacitors of the solar side carry the pulses of Q1. At 20 A of the inductor each gets about 5 A RMS, from 36 V to 13 V as
from 60 V to 26 V. The schematic has 2.75 A for this type, which is its rating at 105 °C and 100 kHz. By the usual formula,
I/2 · √(D · (1 - D)), 11 A of the inductor are the limit at a duty D of 0.5. Capacitors that stay much cooler than 105 °C stand more: how much
is not checked here.

## The load is not quite off with a battery of 24 V

The firmware keeps the charge pump running while the load is off. The gate of Q7 is then not at 0 V: R58
(100 kΩ, from the charge pump) and R59 (10 kΩ, to GND through T5) divide the voltage of the pump.

| Battery | Gate of Q7 | Current in a load of 5 Ω, typical Q7 | The same with the lowest threshold (2 V) |
|---|---|---|---|
| 12.8 V | 1.7 V | 0 mA | less than 10 mA |
| 28.8 V | 2.95 V | about 60 mA, 1.6 W in Q7 | about 180 mA, 5 W in Q7 |

The threshold of the IPA045N10N3G is 2 V to 3.5 V, typically 2.7 V, and is lower when it is warm.

## The panel supplies the board while the load is off

T2 is meant to switch the supply of the board from the panel to the battery as soon as the charge pump runs. For this the pump has to be about 6.6 V
above the battery (R65 and R19 at the base of T2). While the load is off, the way through R58 and R59 takes about 0.3 mA from the pump, whose
10 nF at 5 kHz act like 20 kΩ. So it only gets 5.7 V above a battery of 12.8 V, and 3.7 V above one of 28.8 V.

The panel then goes on supplying the board, with up to about 45 V. If the converter runs at this time, T10 makes the 12 V for the gate driver
from it, at about 13 mA: 0.29 W from a panel of 36 V, and 0.45 W from one of 60 V. The BC846B is for 0.225 W (FR-5 board, 25 °C). With the
load on, the pump is about 8 V above the battery, T2 works, and T10 has at most 0.22 W.

# Other symbols

The connections are compared by the numbers of the pads, so these do not show in the comparison:

- U4 has KiCad's symbol of the LMR16006Y-Q1, the automotive version, with the same pins.
- The symbols of U1, U3 and U5 are our own (`symbols/`): KiCad has none.
- The transistors, diodes, resistors and capacitors have the symbols of KiCad, and not those of the libraries of Libre Solar.

# Not in the netlist

- The net class `Power` (tracks of 0.4 mm, for `GND` and `+3V3`) is only in the file of the board, as usual for KiCad 5.
- The names of the nets are mostly those of the original. Nets of one block have the name of the block in front. The board calls 3.3 V
  `+3V3`, the converted schematics `+3.3V`.
