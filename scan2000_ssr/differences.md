# Intended differences

There are none. The rewrite has all 157 parts of the netlist of the original, equal in reference, value, footprint, flags,
manufacturer, order number and connections. `refs.toml` allows no exception.

# Kept from the original

These looked odd to us, or need a word of explanation. The rewrite has them as they are in the schematics.

## The shunts R61 and R62 are only marked by a field

Each is 2 mΩ between HI and LO of a channel (1 and 11), to measure a current with that channel. The schematic calls them
optional. **Mounted, they short the channel for every other measurement.** They have the field `Config` with the text
`do not fit`, which the author's tool for the bill of materials reads (`fit_field` in `bom.ini`). KiCad does not know this field, and its own
flag, DNP, is not set, unlike for the test points. So the bill of materials and the
position file that KiCad 10 exports have both resistors, even when told to leave out the DNP parts (`--exclude-dnp`). In the original, `config.kibot.yaml` names no filter for the position file;
we have not run that tool, so we do not know what it does with them.

The solder jumpers JP1 and JP2 have the same field. They are no parts to buy, and are marked as not in the bill of materials.

## Symbols of other parts

Three values do not belong to the symbol that they are on. The pins are the same, as the datasheets say:

| Part | Value | Symbol | Pins of the datasheet |
|---|---|---|---|
| the relays | TLP3558A | TLP222A | 1 anode, 2 cathode, 3 and 4 drains (Rev.4.0.A, page 2) |
| U50 | LDK130M33RY | TPS73018DBV | 1 IN, 2 GND, 3 EN, 4 BYP, 5 OUT (table 1) |
| U49 | TLV71312PQDBVRQ1 | MIC5365-3.3YD5 | 1 IN, 2 GND, 3 EN, 4 not connected, 5 OUT (page 3) |

The oscillator U1 (ASDAIG) is on the symbol of the ASDMB, with the same pins too. The symbol of U48 is for the wide package (`SS`), while
the footprint and the order number (`SN`) are both for the narrow one.

## One pin of the FPGA drives two relays

Each of the 22 outputs feeds two LEDs through 330 Ω each: about 10 mA in the simulation, and 13 mA at most. The datasheet of the FPGA gives the
voltage of a pin for up to 8 mA (Lattice DS1040 3.4, page 3-6, LVCMOS 3.3). It is no maximum rating, and the relays close anyway: see
"Simulations" in the README, and `tests/drive.rs`.

## The net class HV

The project has a net class `HV` with a clearance of 0.75 mm, for the two nets of the terminals `Sense`. In the netlist that
KiCad 10 exports they have the class `Default`: the sheet is named `Input/Sense pins`, which is `Input{slash}Sense pins` in the
name of a net, and the pattern of the class has the `/`. The other nets that carry the measured voltage have no class of their own.

It does not seem to matter for the board: its tracks for the measured voltages are all 0.75 mm wide, and at least 1.7 mm from the
tracks of other nets. We compared only the tracks, not the pads and the planes.

## GND1 is not connected to GND

`GND1` is the ground of the PLL in the FPGA, with two capacitors (C13, C14). It is a net of its own on purpose: the FPGA connects it to GND
inside, as a note in the schematic says. ERC cannot know that, so the code declares both supplies of the PLL (`pll_supply` in `src/fpga.rs`).
