# Intended differences

All 29 parts of the netlist of the original are here, equal in reference, value, flags, order number and connections. One
thing differs, for two parts. `refs.toml` lists it, and the comparison fails at any other.

## Library of the footprint of the buttons

The schematic gives the buttons SW1 and RST1 the footprint `SW_B3U-1000P`, without a library. KiCad cannot find it by this name. On the board
of the original both are `snapeda:SW_B3U-1000P`, and so they are here.

# Kept from the original

These looked odd to us, or need a word of explanation. The rewrite has them as they are in the schematic. Nothing was tried on a real board.

## One GND of the module is not connected

Pin 24 of the module U1 is marked as not connected, and has no copper on the board either. The manual of the module (E73-2G4M08S1C, v1.9, page 6) lists
it with the pins 5 and 21 as GND, to be connected to the ground. These two are. The author [left out the pads under the
module](https://github.com/rbaron/b-parasite/issues/75#issuecomment-1325444529), this one included, to have room for the tracks on two layers. It probably does no harm, as the module
should connect its grounds inside, which the manual does not say.

## No capacitor at the supply of the module

The only capacitor of the supply on the board is C2, 100 nF. The schematic draws it beside the temperature sensor U2, and the board has it there
too. So the peaks of the radio come from the cell, and from the capacitors inside the module, whose values the manual does not give.
The datasheet of the chip (nRF52840 Product Specification v1.1, page 80) asks for 2.7 µF to 5.5 µF at its supply. The README has [what more capacitance would
change](README.md#the-end-of-the-cell) when the cell is nearly empty.

We reported this to the author [on 2027-01-01](https://github.com/rbaron/b-parasite/discussions/254), and that the firmware [keeps all of its
RAM](README.md#with-its-firmware) in the sleep.

## Load capacitors of the crystal

The crystal Y1 (LCSC C32346, Epson Q13FC13500004) is specified for a load of 12.5 pF. Its two capacitors of 12 pF are in series for it, which makes
6 pF. The pins of the chip and the tracks add a few pF. With less than 12.5 pF it runs a little fast, which matters little for a
sensor that wakes up every ten minutes.

## A pin of the firmware without a wire

The [firmware](https://github.com/rbaron/b-parasite/blob/bf15ebdea04510444007a2cd30b709951ef62fd7/code/prstlib/src/adc.c#L154) sets P1.10 (`fast_disch`) high while it
measures the moisture. On this version of the board nothing is connected to that pin (2 of U1): the PWM itself drives the transistor Q1, which discharges the
electrode.

## The electrode is not in the schematic

The capacitor that the soil changes is copper on the board: a track of the net `CPARA`, and the GND around it. The schematic has only the
net, which ends at the test pad TP5. So its capacitance is in no netlist, neither here nor in the original.
