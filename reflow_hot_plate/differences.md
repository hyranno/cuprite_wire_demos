# Intended differences

The two boards that are written so far, the front panel (17 parts) and the heatbed (6 parts), are equal to the original in
references, values, footprints, order numbers and connections. One flag differs, which does not change the circuit.

## Holes and fiducials in the BOM

The symbols of the mounting holes and the fiducials in KiCad's library are now marked to be left out of the BOM. The
original was drawn with older ones, and on its front panel H1 to H5 and FID1 to FID3 are in the BOM. The rewrite uses the
library as it is now. On the heatbed, the author has left the holes out too.

# Kept from the original

## The heater is not in the netlist

The heater is the trace of the heatbed between J1 and J2, 2.5 m long. The schematic draws it as a wire, so for KiCad the two
pads are one net without resistance. The rewrite has the same net. The resistance is only in a note: 2.74 Ω cold and
4.81 Ω hot, for 5 A from 24 V. By this note the cold heater takes 24 V / 2.74 Ω = 8.8 A, more than the 5 A of the supply that
the README of the original names.

## The current of the power LED

A note next to D1 has `V_F = 2 V` and `I_F = 10 mA`. With R1 = 270 Ω at 3.3 V, 2 V leave 4.8 mA. The LED is less bright
than with 10 mA, and nothing else depends on it.

# Not compared

The links to the datasheets, which the original has at some parts, are not in the rewrite.
