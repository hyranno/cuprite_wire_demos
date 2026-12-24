# cuprite_wire demos

Existing open-hardware boards, rewritten in Rust with
[cuprite_wire](https://github.com/hyranno/cuprite_wire) and compared with their KiCad schematics.

**These are unofficial rewrites. They are not made or endorsed by the authors of the originals.**

| Directory | Original | State |
|---|---|---|
| [`royalblue54l_feather/`](royalblue54l_feather/) | [RoyalBlue54L Feather](https://github.com/LordsBoards/RoyalBlue54L-Feather-Hardware) by Lord's Boards | 3 of 4 sheets (all but `Connectors`) |

## Running

Needs Rust, Python 3.11 or later, and KiCad 10 (its symbol and footprint libraries, and `kicad-cli`
for the last command).
The devcontainer in `.devcontainer/` has all of them.

```sh
cargo test                                      # ERC
python3 -m unittest discover tools/compare      # the comparison tool
cargo run -p royalblue54l_feather -- out        # writes out/board.net and out/board.snapshot
python3 tools/compare/compare.py royalblue54l_feather/refs.toml royalblue54l_feather/original.net out \
    --sheet /nPM1300/ --sheet /Debugger/ --sheet /nRF54L15/
python3 tools/compare/export_original.py --check \
    royalblue54l_feather/original/RoyalBlue54L-Feather.kicad_sch royalblue54l_feather/original.net
```

## What is compared

The parts, their values, footprints, DNP and BOM flags and order numbers, and which pads are connected.
Net names and symbols are not compared. The references differ, as cuprite_wire numbers the parts itself:
`refs.toml` maps the names in the code to the references of the original. Intended differences,
pads with another number included, are listed there and explained in `differences.md`; any other one is an error.

With `--sheet`, only connections between the parts of the sheet are compared. A wire from the sheet
to the wrong net of another sheet is found only when the whole board is compared.

## Licenses

The tools are under the MIT license ([`LICENSE`](LICENSE)). Each demo is under the license of its
original, the rewritten code included: see `LICENSE` and `NOTICE` in its directory.
