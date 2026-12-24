# cuprite_wire demos

Existing open-hardware boards, rewritten in Rust with
[cuprite_wire](https://github.com/hyranno/cuprite_wire) and compared with their KiCad schematics.

**These are unofficial rewrites. They are not made or endorsed by the authors of the originals.**

| Directory | Original | State |
|---|---|---|
| [`royalblue54l_feather/`](royalblue54l_feather/) | [RoyalBlue54L Feather](https://github.com/LordsBoards/RoyalBlue54L-Feather-Hardware) by Lord's Boards | the whole circuit, but for the logo |

## Running

Needs Rust, Python 3.11 or later, ngspice, and KiCad 10 (its symbol and footprint libraries, `kicad-cli`
and `cargo-cuprite` 0.9.0 for the last commands).
The devcontainer in `.devcontainer/` has all of them.

```sh
cargo test                                      # ERC, simulations and the snapshot
python3 -m unittest discover tools/compare      # the comparison tool
cargo run -p royalblue54l_feather -- out        # writes the netlist, its snapshot and the drawings to out/
python3 tools/compare/compare.py royalblue54l_feather/refs.toml royalblue54l_feather/original.net out
python3 tools/compare/export_original.py --check \
    royalblue54l_feather/original/RoyalBlue54L-Feather.kicad_sch royalblue54l_feather/original.net
# Downloads 3 footprints of the original that are not in this repository (see its NOTICE).
python3 tools/fetch_footprints.py royalblue54l_feather/footprints.toml out/footprints
# One of them needs to be saved again by KiCad 10 (finding 14).
kicad-cli fp upgrade out/footprints/RoyalBlue54L-Feather-Connector_FFC-FPC.pretty
cargo cuprite check-footprints --footprints out/footprints \
    --footprints royalblue54l_feather/libs/nordic-lib-kicad/footprints out/board.net
```

## What is compared

The parts, their values, footprints, DNP and BOM flags and order numbers, and which pads are connected.
Net names and symbols are not compared. The references differ, as cuprite_wire numbers the parts itself:
`refs.toml` maps the names in the code to the references of the original. Intended differences,
pads with another number included, are listed there and explained in `differences.md`; any other one is an error.

While a rewrite is incomplete, `--sheet /nPM1300/` compares only the parts of a sheet and the connections
between them. A wire from the sheet to the wrong net of another sheet is found only when the whole board
is compared.

## The snapshot

`board.snapshot` of a demo is its netlist as text, with the parts by their names in the code. A test fails when
the circuit differs from it, so a pull request that changes the circuit shows the change there, such as one
line for a value or a pin that moves to another net:

```sh
CUPRITE_WIRE_UPDATE_SNAPSHOTS=1 cargo test board_snapshot
```

## Drawings

`out/schematic/` has a drawing of each block as JSON. netlist2svg (Node.js, in the devcontainer) makes an SVG of it, and
`kicad-cli` one of each sheet of the original, to look at them side by side:

```sh
SKIN=$(npm root -g)/@johnnycubides/netlist2svg/skin/analog.svg
for json in out/schematic/*.json; do
    netlist2svg "$json" --skin "$SKIN" -o "${json%.json}.svg"
done
kicad-cli sch export svg -o out/original royalblue54l_feather/original/RoyalBlue54L-Feather.kicad_sch
```

The layout is automatic, and the original is easier to read (finding 18 in `royalblue54l_feather/findings.md`). The
drawings are for checking what the code connects.

## Licenses

The tools are under the MIT license ([`LICENSE`](LICENSE)). Each demo is under the license of its
original, the rewritten code included: see `LICENSE` and `NOTICE` in its directory.
