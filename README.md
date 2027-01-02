# cuprite_wire demos

Existing open-hardware boards, rewritten in Rust with
[cuprite_wire](https://github.com/hyranno/cuprite_wire) and compared with their KiCad schematics.

**These are unofficial rewrites. They are not made or endorsed by the authors of the originals**, nor by the makers of
the products they are for. Nobody has built or measured a board from them: to make one, use the original.

| Directory | Original | State | License |
|---|---|---|---|
| [`royalblue54l_feather/`](royalblue54l_feather/) | [RoyalBlue54L Feather](https://github.com/LordsBoards/RoyalBlue54L-Feather-Hardware) by Lord's Boards | the whole circuit, but for the logo | [CERN-OHL-P-2.0](royalblue54l_feather/LICENSE) |
| [`b_parasite/`](b_parasite/) | [b-parasite](https://github.com/rbaron/b-parasite), a soil moisture sensor on a coin cell, by rbaron | the whole circuit, with simulations of the moisture, compared with the calibration of the author, of the light and of the end of the cell, and with its firmware on Zephyr, for the current and the life of the cell | [CC-BY-SA-4.0](b_parasite/LICENSE) |
| [`beogram_riaa/`](beogram_riaa/) | [BeoGram 4002 RIAA Preamp](https://github.com/leicht-io/BeoGram-4002-RIAA) by Christian Leicht | the whole circuit, with simulations of the RIAA curve, the noise, the supply and the mute relay | [CERN-OHL-S-2.0](beogram_riaa/LICENSE) |
| [`linear_lab_psu/`](linear_lab_psu/) | [Linear lab power supply, 0–30 V / 0–3 A](https://github.com/pmatecki97/linear-lab-psu-0-30v-3a) by Paweł Matecki | the whole circuit, with simulations of the rails, the voltage loop, the current limit and the stress of the parts | [CERN-OHL-P-2.0](linear_lab_psu/LICENSE) |
| [`mppt_2420_hc/`](mppt_2420_hc/) | [MPPT 2420 HC](https://github.com/LibreSolar/mppt-2420-hc), a solar charge controller, by Libre Solar | the whole circuit, with simulations of the measurements, the converter, the supplies and the switch of the load, and with its firmware on Zephyr | [CERN-OHL-W-2.0](mppt_2420_hc/LICENSE) |
| [`reflow_hot_plate/`](reflow_hot_plate/) | [Reflow hot plate](https://github.com/ikajdan/reflow-hot-plate) by Ignacy Kajdan | the whole circuits of its three boards, connected to each other, with simulations of the PT100 circuit, the switch of the heater and the control of the temperature by the firmware | [MIT](reflow_hot_plate/LICENSE) |
| [`scan2000_ssr/`](scan2000_ssr/) | [SCAN2000](https://github.com/PatrickBaus/SCAN2000), a scanner card for multimeters with solid-state relays and an FPGA, by Patrick Baus | the whole circuit, with simulations of the drive of the relays, of switching between channels and of what the open relays do to a measurement, and with its gateware on recorded signals | [CERN-OHL-W-2.0](scan2000_ssr/LICENSE) |
| [`shrike_analog/`](shrike_analog/) | [Shrike Analyzer](https://github.com/gear2nd-droid/shrike_analyzer), the analog carrier board of a logic analyzer, with delta-sigma converters around an FPGA, by gear | the whole circuit, with simulations of the DACs and of the inputs of the ADCs, and of the whole loops of the ADCs with the unmodified design of the FPGA | [CERN-OHL-S-2.0](shrike_analog/LICENSE) |

The hot plate also [runs in a browser](https://hyranno.github.io/cuprite_wire_demos/reflow_hot_plate/), with its firmware.

The README of each demo tells what is the same as in the original, and what was better in the schematic or in the code.

### Where to see a feature

Every demo has its part types from the KiCad libraries (`kicad_part!`), ERC of each block and of the whole board, the
references of the original (`refs.toml`) and a snapshot of the netlist. These are in some of them only:

| Feature of cuprite_wire | Where to look |
|---|---|
| Signals that belong together, connected as one (`Interface`, `connect_interface`) | [`signals.rs`](royalblue54l_feather/src/signals.rs), [`lib.rs`](royalblue54l_feather/src/lib.rs) of the RoyalBlue54L Feather |
| Several boards with the cable between them (`instantiate_board`, `connect_pin_map`), and wrong cables that ERC finds, also where the boards have other names for a wire (`allow_board_names`) | [`lib.rs`](reflow_hot_plate/src/lib.rs), [`hot_plate.rs`](reflow_hot_plate/tests/hot_plate.rs) of the hot plate |
| Symbols of our own (`symbol_dir`), and footprints that are only on the web (`footprint_pads`) | [`parts.rs`](reflow_hot_plate/src/parts.rs), [`Reflow_Hot_Plate.kicad_sym`](reflow_hot_plate/symbols/Reflow_Hot_Plate.kicad_sym) of the hot plate |
| One block used twice, with another value (`SubcircuitGenerator` with a field) | [`Voltage`](mppt_2420_hc/src/measurement.rs), [`lib.rs`](mppt_2420_hc/src/lib.rs) of the charge controller |
| One block used 22 times, in two banks that are mirrored | [`relays.rs`](scan2000_ssr/src/relays.rs) of the scanner card |
| A symbol of KiCad with a footprint that has another pad number (`pads`) | [`parts.rs`](reflow_hot_plate/src/parts.rs) of the hot plate |
| A part that differs from its type in one place: the prefix of its reference (`with_ref_prefix`), or a flag of its KiCad symbol that is cleared (`with_in_bom`, `with_on_board`) | [`mcu.rs`](b_parasite/src/mcu.rs) of the soil moisture sensor, [`lib.rs`](scan2000_ssr/src/lib.rs) of the scanner card |
| Net classes for the layout (`net_class`) | [`power_supply.rs`](reflow_hot_plate/src/control_board/power_supply.rs) of the hot plate, [`lib.rs`](royalblue54l_feather/src/lib.rs) of the RoyalBlue54L Feather |
| A symbol with corrected pin types (`pin_types`) | [`parts.rs`](royalblue54l_feather/src/parts.rs) of the RoyalBlue54L Feather |
| An ERC conflict allowed for single pins (`erc_allow_pin`) | [`pmic.rs`](royalblue54l_feather/src/pmic.rs) of the RoyalBlue54L Feather |
| Parts that are not mounted, nor simulated (`dnp`, `SpicePartInfo::Excluded`) | [`mcu.rs`](royalblue54l_feather/src/mcu.rs) of the RoyalBlue54L Feather |
| A part with several units, each with its model (`unit_pins`, `sim`) | [`parts.rs`](beogram_riaa/src/parts.rs) of the BeoGram preamp |
| A chip whose units are in several blocks (`shared_part`, `place_unit`) | [`adc.rs`](shrike_analog/src/adc.rs), [`lib.rs`](shrike_analog/src/lib.rs) of the carrier board |
| Operating point and DC sweep (`Op`, `Dc`) | [`supply.rs`](beogram_riaa/tests/supply.rs) of the BeoGram preamp |
| Frequency response (`Ac`) | [`riaa.rs`](beogram_riaa/tests/riaa.rs) of the BeoGram preamp |
| Noise, and how much of it each part makes (`Noise`, `by_part`, `contribution_at`, a model with noise) | [`noise.rs`](beogram_riaa/tests/noise.rs), [`parts.lib`](beogram_riaa/models/parts.lib) of the BeoGram preamp |
| Tolerances: worst case, sensitivities and Monte Carlo (`Tolerance`, `Samples`) | [`parts.rs`](beogram_riaa/src/parts.rs), [`riaa.rs`](beogram_riaa/tests/riaa.rs) of the BeoGram preamp |
| Tolerances of a model, such as the offset of an amplifier (`with_param_tolerance`) | [`parts.rs`](reflow_hot_plate/src/parts.rs), [`pt100.rs`](reflow_hot_plate/tests/pt100.rs) of the hot plate |
| A net with a name for the simulation only (`sim_alias`) | [`heater_driver.rs`](reflow_hot_plate/src/control_board/heater_driver.rs) of the hot plate |
| Times between events in a transient (`Tran`, `Threshold`) | [`mute.rs`](beogram_riaa/tests/mute.rs) of the BeoGram preamp |
| Stability of a loop (`loop_gain`, `phase_margin`) and its response to a load step | [`stability.rs`](linear_lab_psu/tests/stability.rs) of the power supply |
| Current and power of a part (`device_parameter`) | [`current_limit.rs`](linear_lab_psu/tests/current_limit.rs) of the power supply |
| Maximum ratings of the parts (`ratings`, `with_ratings`), and what they get compared with them (`StressCheck`) | [`parts.rs`](linear_lab_psu/src/parts.rs), [`stress.rs`](linear_lab_psu/tests/stress.rs) of the power supply |
| A converter that switches, from a given state on (`with_uic`, `initial_condition`), and a model compared with the test circuits of its datasheet | [`half_bridge.rs`](mppt_2420_hc/tests/half_bridge.rs), [`models.rs`](mppt_2420_hc/tests/models.rs) of the charge controller |
| Warnings as errors (`deny_warnings`, `DenyOptions`, `assert_allowances_used`), and ideal parts for a test bench (`devices::Resistor`, `instantiate_connected`) | [`common/mod.rs`](b_parasite/tests/common/mod.rs), [`erc.rs`](b_parasite/tests/erc.rs) of the soil moisture sensor |
| A function of a signal (`Signal::map`) | [`switching.rs`](scan2000_ssr/tests/switching.rs) of the scanner card |
| A whole board on its transformer, with other values than in the code (`with_changed`) and a load given by a formula (`Behavioral`) | [`common/mod.rs`](linear_lab_psu/tests/common/mod.rs) of the power supply |
| A firmware on the traits of `embedded-hal` that runs together with the circuit (`cuprite_wire_embedded_hal`: `Board`, `Firmware`), and a chip on its SPI bus (`SpiChip`) | [`firmware/`](reflow_hot_plate/firmware/src/lib.rs), [`bench/`](reflow_hot_plate/bench/src/lib.rs) of the hot plate |
| An existing firmware in C, without a change in it, that runs together with the circuit | [`c_firmware/`](reflow_hot_plate/c_firmware/src/lib.rs), [what it took](reflow_hot_plate/README.md#the-c-firmware-as-it-is) of the hot plate |
| An existing firmware on an RTOS (Zephyr), without a change in it, in a process of its own (`FirmwareProcess`, `DeviceModel`, `CosimDevice`) | [`firmware/`](mppt_2420_hc/firmware/src/lib.rs), [what it took](mppt_2420_hc/README.md#with-its-firmware), [compared with the hot plate](mppt_2420_hc/README.md#two-ways-to-run-a-firmware-in-c) of the charge controller |
| A firmware that sleeps most of the time, which talks to the circuit only when it uses the hardware (`AsyncFirmware` with `receive` and `send` of `FirmwareProcess`) | [`firmware/`](b_parasite/firmware/src/lib.rs), [`wake.rs`](b_parasite/firmware/tests/wake.rs), [what it took](b_parasite/README.md#what-it-took) of the soil moisture sensor |
| The current of a microcontroller and of a chip on its I2C bus, by what they are doing (`PowerModes`, `I2cChip` with `set_supply_current`), and the charge that each mode takes (`charge_by_mode`) | [`firmware/`](b_parasite/firmware/src/lib.rs), [`wake.rs`](b_parasite/firmware/tests/wake.rs) of the soil moisture sensor |
| How long a battery lasts (`PowerBudget`, `average_current_every`, `battery_life_hours`) | [`wake.rs`](b_parasite/firmware/tests/wake.rs), [the results](b_parasite/README.md#how-long-a-cell-lasts) of the soil moisture sensor |
| An existing design for an FPGA in SystemVerilog, without a change in it, in the circuit (`Verilator`, `DCosim`), with recorded signals as its input (`DigitalSequence`) | [`bench.rs`](scan2000_ssr/tests/gateware/bench.rs), [what it took](scan2000_ssr/README.md#with-its-gateware), [compared with a firmware in C](scan2000_ssr/README.md#compared-with-a-firmware-in-c) of the scanner card |
| The same in a feedback loop with the analog circuit: comparators on the board answer the design, and it answers them, at each edge of its clock | [`gateware.rs`](shrike_analog/tests/gateware.rs), [the results](shrike_analog/README.md#with-its-gateware), [compared with the scanner card](shrike_analog/README.md#compared-with-the-gateware-of-the-scanner-card) of the carrier board |
| The heat of a plate as a part of the circuit (`Behavioral`), with values that change while it runs (`ControlCharacteristics`) | [`bench/`](reflow_hot_plate/bench/src/lib.rs) of the hot plate |
| A drawing of each block, without a list of their names (`subcircuit_paths`) | [`main.rs`](linear_lab_psu/src/main.rs) of the power supply |
| Drawings with symbols for the MOSFETs (`mosfet_symbols`, `cargo cuprite skin`) | [`main.rs`](reflow_hot_plate/src/main.rs) of the hot plate, [the commands](#drawings) |
| A simulation in a browser (`cuprite_wire_web`) | [`web/`](reflow_hot_plate/web/), [`build_web.py`](tools/build_web.py) of the hot plate |
| Digital outputs on a bus, and rise times (`DigitalDriver`, `rise_time`) | [`i2c.rs`](royalblue54l_feather/tests/i2c.rs) of the RoyalBlue54L Feather |
| A block simulated without the parts that have no model (`exclude_unsupported`) | [`i2c.rs`](royalblue54l_feather/tests/i2c.rs) of the RoyalBlue54L Feather |

## Running

Needs Linux, Rust, gcc, Python 3.11 or later, ngspice with its shared library (`libngspice0`), and KiCad 10 (its symbol and footprint libraries, `kicad-cli`
and `cargo-cuprite` 0.13.1 for the last commands).
The devcontainer in `.devcontainer/` has all of them. CI runs these commands and those for the drawings.
The page for a browser is built by other commands, which a workflow of its own runs: see the [README of the hot plate](reflow_hot_plate/README.md#in-a-browser).
So are the tests of the charge controller and of the soil moisture sensor with their firmware, which `cargo test` lists as ignored: see the READMEs of
[the one](mppt_2420_hc/README.md#with-its-firmware) and [the other](b_parasite/README.md#with-its-firmware).
So are those of the scanner card and of the carrier board with their gateware, which need Verilator: see the READMEs of
[the one](scan2000_ssr/README.md#with-its-gateware) and [the other](shrike_analog/README.md#with-its-gateware).

```sh
cargo test                                      # ERC, simulations and the snapshot
python3 -m unittest discover tools/compare      # the comparison tool

# For each demo: writes the netlist, its snapshot and the drawings to out/<demo>/, and compares the netlist.
for demo in b_parasite beogram_riaa linear_lab_psu mppt_2420_hc royalblue54l_feather scan2000_ssr shrike_analog; do
    cargo run -p "$demo" -- "out/$demo"
    python3 tools/compare/compare.py "$demo/refs.toml" "$demo/original.net" "out/$demo"
done
# The hot plate has several boards, each with a directory in boards/ and in out/reflow_hot_plate/.
cargo run -p reflow_hot_plate -- out/reflow_hot_plate
for board in control_board front_panel heatbed; do
    python3 tools/compare/compare.py "reflow_hot_plate/boards/$board/refs.toml" \
        "reflow_hot_plate/boards/$board/original.net" "out/reflow_hot_plate/$board"
done
for demo in b_parasite beogram_riaa mppt_2420_hc reflow_hot_plate royalblue54l_feather scan2000_ssr shrike_analog; do
    # Downloads the footprints of the original that are not in this repository (see its NOTICE).
    python3 tools/fetch_footprints.py "$demo/footprints.toml" "out/$demo/footprints"
done
python3 tools/compare/export_original.py --check \
    b_parasite/original/parasite.kicad_sch b_parasite/original.net
python3 tools/compare/export_original.py --check \
    beogram_riaa/original/RIAA.kicad_sch beogram_riaa/original.net
python3 tools/compare/export_original.py --check \
    linear_lab_psu/original/Zasilacz_laboratoryjny.kicad_sch linear_lab_psu/original.net
python3 tools/compare/export_original.py --check \
    mppt_2420_hc/converted/mppt-2420-hc.kicad_sch mppt_2420_hc/original.net
python3 tools/compare/export_original.py --check \
    royalblue54l_feather/original/RoyalBlue54L-Feather.kicad_sch royalblue54l_feather/original.net
python3 tools/compare/export_original.py --check \
    scan2000_ssr/original/SCAN2000.kicad_sch scan2000_ssr/original.net
python3 tools/compare/export_original.py --check \
    shrike_analog/original/ShrikeLite_Analog_2ch.kicad_sch shrike_analog/original.net
# This original is of KiCad 5. Compares the schematics converted to KiCad 10 with its board, which it downloads.
python3 tools/compare/compare_board.py mppt_2420_hc/board.toml mppt_2420_hc/original.net
for board in control_board front_panel heatbed; do
    python3 tools/compare/export_original.py --check \
        "reflow_hot_plate/original/$board/$board.kicad_sch" "reflow_hot_plate/boards/$board/original.net"
    cargo cuprite check-footprints --deny-warnings --footprints out/reflow_hot_plate/footprints "out/reflow_hot_plate/$board/board.net"
done
cargo cuprite check-footprints --deny-warnings --footprints out/b_parasite/footprints out/b_parasite/board.net
cargo cuprite check-footprints --deny-warnings --footprints out/beogram_riaa/footprints out/beogram_riaa/board.net
cargo cuprite check-footprints --deny-warnings out/linear_lab_psu/board.net
# Not --deny-warnings for the charge controller: the pads `~` of its fiducials (FID1 to FID3) are a known warning.
cargo cuprite check-footprints --footprints out/mppt_2420_hc/footprints out/mppt_2420_hc/board.net
cargo cuprite check-footprints --deny-warnings --footprints out/royalblue54l_feather/footprints \
    --footprints royalblue54l_feather/libs/nordic-lib-kicad/footprints out/royalblue54l_feather/board.net
cargo cuprite check-footprints --deny-warnings --footprints out/scan2000_ssr/footprints out/scan2000_ssr/board.net
cargo cuprite check-footprints --deny-warnings --footprints out/shrike_analog/footprints out/shrike_analog/board.net
```

## What is compared

The parts, their references, values, footprints, DNP and BOM flags and order numbers, which pads are connected, and the net classes.
Net names and symbols are not compared. `refs.toml` maps the names in the code to the references of the original,
and the code gives the parts these references (`with_references`). Intended differences,
pads with another number and footprints from another library included, are listed there and explained in `differences.md`; any other one is an error.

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

The hot plate has one snapshot for each board, in `reflow_hot_plate/boards/<board>/`.

## Drawings

`out/<demo>/schematic/` has a drawing of each block as JSON. netlist2svg (Node.js, in the devcontainer) makes an SVG of it, and
`kicad-cli` one of each sheet of the original, to look at them side by side:

```sh
# The skin of netlist2svg, with symbols for MOSFETs and without the compaction of the layout, which fails on the USB block.
SKIN=out/analog.svg
cargo cuprite skin "$(npm root -g)/@johnnycubides/netlist2svg/skin/analog.svg" "$SKIN"
# These two have MOSFETs. Without the skin, as above, they are boxes.
for demo in mppt_2420_hc reflow_hot_plate; do
    cargo run -p "$demo" -- "out/$demo" "$SKIN"
done
for json in out/*/schematic/*.json out/reflow_hot_plate/*/schematic/*.json; do
    netlist2svg "$json" --skin "$SKIN" -o "${json%.json}.svg"
done
kicad-cli sch export svg -o out/b_parasite/original b_parasite/original/parasite.kicad_sch
kicad-cli sch export svg -o out/beogram_riaa/original beogram_riaa/original/RIAA.kicad_sch
kicad-cli sch export svg -o out/linear_lab_psu/original linear_lab_psu/original/Zasilacz_laboratoryjny.kicad_sch
kicad-cli sch export svg -o out/mppt_2420_hc/original mppt_2420_hc/converted/mppt-2420-hc.kicad_sch
kicad-cli sch export svg -o out/royalblue54l_feather/original \
    royalblue54l_feather/original/RoyalBlue54L-Feather.kicad_sch
kicad-cli sch export svg -o out/scan2000_ssr/original scan2000_ssr/original/SCAN2000.kicad_sch
kicad-cli sch export svg -o out/shrike_analog/original shrike_analog/original/ShrikeLite_Analog_2ch.kicad_sch
for board in control_board front_panel heatbed; do
    kicad-cli sch export svg -o "out/reflow_hot_plate/$board/original" "reflow_hot_plate/original/$board/$board.kicad_sch"
done
```

The layout is automatic, and the original is easier to read (see "Schematic or code?" in the README of the demo). The
drawings are for checking what the code connects. The parts have the same references in both.

## Importing into pcbnew

`kicad-cli` cannot import a netlist, so this is done by hand, after the commands above:

1. Make a KiCad project, and add the libraries `out/<demo>/footprints/*.pretty` and, for the RoyalBlue54L Feather,
   `royalblue54l_feather/libs/nordic-lib-kicad/footprints/*.pretty` to its footprint library table, each under
   the name of its directory without `.pretty`.
2. In the PCB editor, import `out/<demo>/board.net` with File > Import > Netlist, place the footprints and save.
3. Check the board: `cargo cuprite check-board out/<demo>/board.net <board>.kicad_pcb`

## Licenses

The license depends on the directory:

- `royalblue54l_feather/`: CERN-OHL-P-2.0 (permissive)
- `b_parasite/`: CC-BY-SA-4.0 (share alike: changed versions stay under this license)
- `beogram_riaa/`: CERN-OHL-S-2.0 (strongly reciprocal: changed versions stay under this license)
- `linear_lab_psu/`: CERN-OHL-P-2.0 (permissive)
- `mppt_2420_hc/`: CERN-OHL-W-2.0 (weakly reciprocal: changed versions stay under this license)
- `reflow_hot_plate/`: MIT, with the copyright of the original too
- `scan2000_ssr/`: CERN-OHL-W-2.0 (weakly reciprocal: changed versions stay under this license)
- `shrike_analog/`: CERN-OHL-S-2.0 (strongly reciprocal: changed versions stay under this license); the design of the FPGA in `original/gateware/` is MIT OR Apache-2.0
- everything else, such as `tools/`: MIT ([`LICENSE`](LICENSE))

Each demo has the license of its original, the rewritten code included. `LICENSE` and `NOTICE` in its directory
have the details. The demos share no code with each other.
