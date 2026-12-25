# Findings about cuprite_wire 0.9.0

What we ran into while rewriting this board. "Kind" is one of: missing API, unclear error, ERC, documentation,
work for a part, better in a schematic.

## Sheet nPM1300

### 1. A pin conflict cannot be allowed for two pins only

- Kind: missing API (ERC)
- `LSOUT1` and `LSOUT2` of the PMIC are both on GND on purpose. `erc_allow(gnd, ErcRule::PinToPin)` allows
  every conflict on GND, so an output of another part shorted to GND is no longer found.
  `ErcSettings` is wider still.
- Workaround: `tests/erc.rs` compares the violations with a list. Such a list is not available to
  `assert_clean` or to a program that only prints the report.
- Wish: allow a rule for given pins, e.g. `erc_allow_pins([pmic["lsout1"], pmic["lsout2"]], PinToPin)`, and
  report an allowance that is not used.

### 2. The trace of a pin conflict is the line of the part, not of the connection

- Kind: unclear error
- All violations of the PMIC point to `instantiate_part` (`src/pmic.rs`), the same line for both pins and the
  note. With a part of 33 pins this does not tell which `connect` to look at. The README of cuprite_wire says that
  "violations point to the line of the Rust source that made the connection".
- Workaround: search for the pin names.
- Wish: trace a pin also to the `connect` calls that put it on the net, or correct the README.

### 3. `check_subcircuit` names nets after pins, not ports

- Kind: unclear error
- The net of the port `vsys` is reported as `Net-(D1-A)` and that of `gnd` as `Net-(U1-AVSS)`. The names of the
  ports are known, and are what the reader knows the nets by.
- Wish: name an unlabeled net of a port after the port.

### 4. The type to give a ground port conflicts with grounded outputs

- Kind: ERC
- The documentation advises `PowerOut` for the port `gnd`. An unused output that is grounded in the block
  is then reported once more, against `port gnd`. On the board, the same happens with a `power_flag` on GND.
  This is KiCad's rule as well (output and power output conflict), so it is noise rather than a mistake; it
  makes finding 1 more frequent.

### 5. References are only automatic

- Kind: missing API
- A board that exists has its references on the silkscreen, in the BOM and in the documents. The rewrite gets
  others, and there is no documented way to give one to an instance. The comparison needs a table (`refs.toml`).
- Workaround: `Netlist::snapshot()` gives the reference of each instance path, so the table can be by name and
  does not change when a part is added. This worked without any change to cuprite_wire.
- Wish: a reference for an instance, e.g. `PartExt::with_ref("R4")`. Needed by anyone who moves an existing
  board to cuprite_wire.

## Sheet Debugger

### 6. A net name cannot have an overbar

- Kind: missing API
- The original names a net `SWD_TRG.~{RESET}`. `NetLabel::local("SWD_TRG.~{RESET}")` is the error `InvalidName`:
  "'{' is reserved for escape sequences such as {slash}". Pin names may have the markup (`Net-(J1-~{RESET})` is
  made automatically), so only labels given by hand cannot.
- Workaround: `SWD_TRG.RESET`, which does not tell that the signal is active low.
- Wish: accept KiCad's text markup (`~{...}`, `_{...}`, `^{...}`) in labels, or say in the message that it is not
  supported.

### 7. The pin types of a symbol cannot be corrected

- Kind: missing API (ERC)
- The symbol of the nRF52833 has the type `unspecified` for 40 of its 41 pins. Each connected one is a
  warning, in KiCad as well. `Part::extra_pin_types` is only for pins without a type, and `kicad_part!` has no
  option for it. So VDD, an output here, needs a `power_flag`, and nothing checks that GND or a supply is on the
  right pin.
- Workaround: `tests/erc.rs` ignores conflicts of `unspecified` pins, for all parts of the block.
- Wish: an option of `kicad_part!` such as `pin_types: { "8" => power_out }`. In a schematic one would have to edit
  a copy of the symbol, so this could be an advantage of the code.

### 8. A grounded bidirectional pin conflicts with the port `gnd`

- Kind: ERC
- Finding 4 again, for the pins of the unused channel of the level shifter: `bidirectional` and `power_out` is
  a warning, which the original does not have, as no pin of type `power_out` is on its GND.

## Sheet nRF54L15

### 9. A footprint that cannot be shipped has to be given unchecked

- Kind: missing API
- The footprint of the NFC connector is not in this repository (see `NOTICE`). `kicad_part!` needs to
  read the footprint, so the type is declared with another connector that has the same pad numbers, and
  `with_footprint` sets the right name. Its pads were compared by hand once.
- Workaround: `nfc_connector` in `src/parts.rs`, the only function that makes the part.
- Wish: an option that names the footprint and lists its pads (`footprint_pads: ["1", "2", ...]`), so that the
  symbol is still checked against them and no unrelated footprint appears in the code.

### 10. `with_footprint` takes a `LibId`, and the documentation does not show it

- Kind: documentation
- `kicad_part!` takes `"Library:Name"`, so we gave `with_footprint` the same string. It needs
  `cuprite_wire::kicad::LibId::new(library, name)`, which returns a `Result`. The section on overriding an
  instance (`circuits.md` 2.1) lists the method without its argument, and has no example.
- Wish: an example there, or accept a string and report a bad one when the netlist is made, as labels do.

### 11. The netlist does not tell which part a bypass capacitor belongs to

- Kind: better in a schematic
- C9 and C12 are both between VDD and GND. The drawing places C12 next to the flash; the netlist does not
  say so. We first put both at the module, and ERC and the comparison were content.
- In the code, the capacitor is now in the block `Flash`, where the relation is explicit. But moving a
  design from a netlist loses it, and no tool here can find the mistake: look at the drawing.

## Sheet Connectors and the whole board

### 12. `kicad_part!` does not take a symbol without pins

- Kind: missing API
- `Mechanical:MountingHole` is the error "the symbol has no pins". Mounting holes, fiducials and logos are in
  the netlist of a KiCad schematic, and the import into the board places them.
- Workaround: `MountingHole` in `src/parts.rs` implements `Part` by hand, about 25 lines for one hole. `Part` with no
  pin works: the netlist, ERC and the snapshot are right. But nothing checks that the symbol and the
  footprint exist.
- Wish: accept such symbols.

### 13. No buses

- Kind: better in a schematic
- The signals between the microcontroller and the headers are 5 buses, a reset and 21 wires in all. The
  original draws one line for each bus (`ANALOG{A[0..5]}`). Here each signal is a field in both interfaces, and an
  interface cannot be a field of another one, as all fields have the same type `T`.
- Workaround: the list `HEADER_SIGNALS` in `src/lib.rs`, with `Interface::value` on both sides. A wrong name panics
  when the circuit is built instead of being an error with a trace, and a signal left out of the list is found by
  ERC or the comparison only.
- Wish: interfaces inside interfaces, connected as a whole, e.g. `connect_interface(mcu.spi, headers.spi)`.

### 14. `check-footprints` rejects a footprint written by KiCad 9.0

- Kind: unclear error
- The footprint of the NFC connector (J6) has `(curved_edges no)filter_ratio 0.9)` in the teardrop settings of
  its 7 pads, without the parenthesis before `filter_ratio`. The board file of the original has the same at
  all 349 places, and both say `generator_version "9.0"`, so it was most likely KiCad 9.0 that wrote it. We
  do not know which releases do.
- pcbnew 10 loads the footprint with all pads, and writes the parenthesis when it saves it. `cargo cuprite
  check-footprints` stops with "188:1: unexpected text after the top-level expression", 7 lines behind
  the first of these places, which reads like a damaged end of the file.
- Workaround: `kicad-cli fp upgrade` on the downloaded library, which saves it in the format of KiCad 10.
- Wish: accept this form, as KiCad does, or name the cause and `kicad-cli fp upgrade` in the message.

### Finding 9 again

The footprints of both pin headers are KiCad's with a second pad for each contact, so they are not in this
repository either (see `NOTICE`). `with_footprint` names them, so the footprint of 3 of the 25 types made with
`kicad_part!` is not the one that was checked. `cargo cuprite check-footprints` closes this gap: with the 3 footprints
downloaded, it finds all pads that the netlist uses.

## Simulation of the I2C buses

### 15. A block can be simulated only if every part in it says how

- Kind: missing API
- The rise time of the I2C of the PMIC needs 2 resistors of the block `Mcu`. `to_spice` rejects the block until
  each of the other parts without a model has `spice: excluded` in its type: 7 types here, among them a button
  and a test point. This puts a decision of one test bench into the part types, and a later test that does
  need the LED is no longer told that it has no model.
- The error itself is good: it lists all these parts at once, with their lines.
- Wish: a choice of the test bench, e.g. `SpiceOptions::exclude_unsupported()`, which returns what it left out.

### 16. Leaving out a part can leave a capacitor floating

- Kind: work for a part
- Without the module, the 2 capacitors at the NFC pins have no DC path to GND. ngspice reports "singular matrix"
  and `Simulation::warnings` returns it, so it was noticed. It has nothing to do with the bus under test.
- Workaround: `SimOptions::rshunt(1e12)` in `tests/i2c.rs`.
- Wish: mention `rshunt` where the documentation describes excluded parts.

## Schematic drawings

### 17. Leaving a resistor out of the simulation turns it into a box in the drawing

- Kind: missing API
- The symbols are inferred from the SPICE description. The unmounted pull-ups R2 and R3 have
  `with_spice(SpicePartInfo::Excluded)` (see finding 15), and were drawn as boxes with 2 pins. The documentation
  gives the rule, but nothing connects it with excluded parts. A crystal has no rule at all, though there is a
  symbol for it.
- Workaround: `with_schematic_symbols` in `src/mcu.rs`.
- Wish: infer `R`, `C`, `L` and crystals from the KiCad symbol, as it is done for LEDs.

### 18. The drawing is right, but the original is much easier to read

- Kind: better in a schematic
- We drew all 7 blocks with netlist2svg 1.2.1, without an error, and compared that of the PMIC with the sheet of the original:
  - Nearly all pins of an IC are in one column on the left, in the order of the part and not by function. The
    `input` and `bidirectional` pins of the PMIC, its supplies and the grounds are mixed.
  - Capacitors between 2 supplies are drawn alone in a corner (finding 11), and the 3 parts of buck 2 are apart.
  - A part that is not mounted looks like any other, so the pull-ups R2 and R3 seem to be there. A pin that is left
    open on purpose has no mark either.
  - The markup of pin names is written as it is: `~{RESET}`, `V_{CCA}`.
- The drawing is good for a check of what the code connects, block by block. It does not replace a schematic
  for a reader who does not know the circuit.
- Wish: mark DNP parts and unconnected pins, and let a part give the side and the order of its pins.

## What worked well

- All 14 part types compiled at the first attempt, including the 2 symbols from the third-party KiCad 8
  library. The pins of the PMIC are a table of 33 names, 9 lines long.
- ERC finds the same 2 conflicts in this block as KiCad 10 with `pin_to_pin` turned on.
- In the schematic, those conflicts are invisible: the project ignores the rule, and nothing says so.
- The comparison of the sheet Debugger (29 parts, 41 pins on the largest) found no wrong wire at the first run.
- `Interface::names` with `from_fn` keeps the ERC test of a block with 13 ports short.
- The pins of the nRF54L15 (45 pads) are a table of signal and pin, `PIN_ASSIGNMENT`, resolved with
  `Interface::value`. In the schematic the same information is spread over labels around the symbol.
- ERC of the sheet nRF54L15 has no violation and needed no exception: its symbols have proper pin types.
- The comparison of that sheet (20 parts) found no wrong wire at the first run either.
- The pinout of the headers is 2 lists of names in the order of the contacts, which can be read next to the
  pinout of the board. The compiler checks their lengths.
- The first comparison of the whole board (70 parts) found no wrong wire, those between the sheets
  included. ERC of the whole board reports only the 5 conflicts already known from the blocks.
- `to_spice` warns that a DNP part is still simulated (`DnpSimulated`). Without it, the unmounted pull-ups R2 and R3
  would have made the external I2C work in the simulation and not on the board.
- The simulations use the same `Mcu` as the board. With 22 kΩ instead of 10 kΩ for the pull-ups, they fail.
- The netlist was imported into pcbnew 10, and `cargo cuprite check-board` found the 70 footprints, their values and
  nets on the saved board.
