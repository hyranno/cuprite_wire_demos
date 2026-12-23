# Intended differences

None in the sheet `nPM1300`: 13 parts are equal in value, footprint, flags, order number and
connections.

# Kept from the original

## Outputs of unused regulators

The original ties the output of the unused buck 1 (`VOUT1`) to `VSYS`, which is an output too, and the
outputs of both unused load switches to GND. ERC reports them as conflicting outputs; KiCad does as
well once `pin_to_pin` is turned on, which the original project sets to "ignore". This may be what the
datasheet asks for with unused regulators, but we have not confirmed it. The rewrite keeps the
connections, and `tests/erc.rs` lists the violations.
