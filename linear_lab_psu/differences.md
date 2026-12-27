# Intended differences

There are none. The rewrite has all 55 parts of the netlist of the original, equal in reference, value,
footprint, flags and connections. `refs.toml` allows no exception.

# Kept from the original

These looked odd to us. The rewrite has them as they are in the schematic. We have not asked the author about them.

## R20 is 2.2k, and 56k everywhere else

R20 and R15 set the gain of the voltage loop. The schematic and the board (`Zasilacz_laboratoryjny.kicad_sch` and
`.kicad_pcb`) have 2.2 kΩ for R20. The bill of materials, the calculations and the LTspice file of the original have 56 kΩ.

| R20 | Gain, 1 + R20 / R15 | Highest output, with 10.2 V of reference |
|---|---|---|
| 2.2 kΩ (schematic and board) | 1.08 | 11.0 V |
| 56 kΩ (the other documents) | 3.07 | 31.4 V |

The prototype was measured at 30.88 V, so it cannot have 2.2 kΩ there. The value in the schematic is most likely a mistake,
and **who builds the board from the schematic or from the values on the PCB gets a supply for 0 V to 11 V**. For 0 V to 30 V,
follow the bill of materials. In the code it is one line, `r_upper` in `src/voltage_loop.rs`.

## The footprints of R14 and R20

Both have the footprint of a power resistor (20 mm long), as R1 has, which dissipates 0.6 W. The bill of materials has
0.25 W for them, and nothing in the circuit needs more. It fits, with long leads.

## The name of the 2N3055

It is Q5 in the schematic and on the board, and Q3 in the README and the bill of materials.
The rewrite follows the schematic. There is no Q3 and no D10 in it.

## The terminal block of the 2N3055

Its footprint has a pitch of 5.00 mm. The bill of materials asks for 5.08 mm, as for the other terminal blocks.

## The license in the title block

The title block of the schematic says MIT. The `LICENSE` file and the README of the original say CERN-OHL-P-2.0, which we
follow (see `NOTICE`).

# Not in the netlist

The schematic also shows U5 (the panel meter), U6 (the module that makes 10 V for it) and J5 (the output jacks). They are
marked as not on the board, so KiCad leaves them out of the netlist, and the rewrite does not have them either. On the
board there are only the terminal blocks for them: J3 and J4.
