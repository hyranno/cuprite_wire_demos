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

## What worked well

- All 7 part types compiled at the first attempt, including the symbol from the third-party KiCad 8
  library. The pins of the PMIC are a table of 33 names, 9 lines long.
- ERC finds the same 2 conflicts in this block as KiCad 10 with `pin_to_pin` turned on.
- In the schematic, those conflicts are invisible: the project ignores the rule, and nothing says so.
