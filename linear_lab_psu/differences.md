# Intended differences

There are none. The rewrite has all 55 parts of the netlist of the original, equal in reference, value,
footprint, flags and connections. `refs.toml` allows no exception.

# Kept from the original

These looked odd to us. The rewrite has them as they are in the schematic. We reported the value of R20, the current limit,
the name of the 2N3055 and the license in the title block to the author
([issue 1](https://github.com/pmatecki97/linear-lab-psu-0-30v-3a/issues/1), 2026-12-27), and the supply of U2 and U3 in a
comment there (2026-12-29).

## R20 is 2.2k, and 56k everywhere else

R20 and R15 set the gain of the voltage loop. The schematic and the board (`Zasilacz_laboratoryjny.kicad_sch` and
`.kicad_pcb`) have 2.2 kΩ for R20. The bill of materials, the calculations and the LTspice file of the original have 56 kΩ.

| R20 | Gain, 1 + R20 / R15 | Highest output, with 10.2 V of reference |
|---|---|---|
| 2.2 kΩ (schematic and board) | 1.08 | 11.0 V |
| 56 kΩ (the other documents) | 3.07 | 31.4 V |

The prototype was measured at 30.88 V, so it cannot have 2.2 kΩ there. The value in the schematic is most likely a mistake,
and **who builds the board from the schematic or from the values on the PCB gets a supply for 0 V to 11 V**. For 0 V to 30 V,
follow the bill of materials. In the code it is one line, `r_upper` in `src/voltage_loop.rs`; the simulations use both values.

The feedback is also stronger with 2.2 kΩ, for which the loop was not designed. In our simulation it
oscillates if C9 has no series resistance, and is stable with 0.1 Ω (`tests/stability.rs`).

## The current limit goes up to 3.9 A, not 3.3 A

The original calculates the highest limit as 10.2 V · 10033 / 66033 / 0.47 Ω = 3.30 A. But the 10.2 V are above the negative output
and not above GND, and the shunt lifts the negative output by 0.47 V for each ampere. With that it is
3.30 A / (1 - 10033 / 66033) = 3.89 A, which the simulation confirms (`tests/current_limit.rs`). RS1, for 5 W, then
gets 7.1 W. A larger R12 would lower the limit.

## The supply of U2 and U3

They are between the unregulated bus and -5.1 V. The original calculates 40.1 V, below the 44 V that an OP07 withstands. The
datasheet recommends 36 V at most, and mains 10 % above those of the prototype give 44.2 V in the simulation without load
(`tests/stress.rs`).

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
