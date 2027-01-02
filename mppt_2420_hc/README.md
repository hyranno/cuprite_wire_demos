# Solar charge controller, in Rust

The [MPPT 2420 HC](https://github.com/LibreSolar/mppt-2420-hc) of Libre Solar (Rev 0.2.3, by Martin Jäger), rewritten with
[cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.13.1. It charges a battery of 12 V or 24 V from a solar panel of up to
80 V, with up to 20 A. An STM32 keeps the panel at its maximum power point (MPPT), and switches a load of up to 20 A.

**This is an unofficial rewrite, not made or endorsed by Libre Solar or Martin Jäger.** Nobody has built or measured a board from it.
To make the charge controller, use the original. Mind that three order numbers in its bill of materials do not fit their
footprints: C40, C41 and RT1 (see [`differences.md`](differences.md)).

## What is the same, and what is not

All 172 parts in the netlist of the original are here, with the same references, values, footprints, order numbers and connections.
The one difference is a flag of the mounting holes and fiducials. CI compares the netlists, and fails at any other.

[`differences.md`](differences.md) has what looked odd to us in the original and was kept.

The original was drawn with KiCad 5, whose schematics `kicad-cli` cannot read. [`original/`](original/) has them unmodified, and
[`converted/`](converted/) in the format of KiCad 10, from which the netlist for the comparison comes. The conversion broke the wires
of one chip. [`NOTICE`](NOTICE) tells how this was repaired. CI compares the result with the board of the original, which was not
converted: it would find such a wire.

## Where to look

| Sheet of the schematic | Code |
|---|---|
| `DC/DC`: the half bridge, the protection of the input, the capacitors | [`src/dcdc.rs`](src/dcdc.rs) |
| `DC/DC` and `MCU`: the current of the inductor, the voltages, the temperature | [`src/measurement.rs`](src/measurement.rs) |
| `Load switch` | [`src/load_switch.rs`](src/load_switch.rs) |
| `Power supply`: what supplies the board, 3.3 V, 12 V and the charge pump | [`src/supply.rs`](src/supply.rs) |
| `MCU`: the microcontroller, the flash memory and the LEDs | [`src/mcu.rs`](src/mcu.rs) |
| `CAN`, with its connectors | [`src/can.rs`](src/can.rs) |
| the root sheet: the terminals and the extension connector | [`src/connectors.rs`](src/connectors.rs) |
| the wires between them | [`src/lib.rs`](src/lib.rs) |

[`src/parts.rs`](src/parts.rs) declares the part types, and [`src/signals.rs`](src/signals.rs) the groups of signals. The commands are
in the [README of the repository](../README.md).

## Simulations

`cargo test -p mppt_2420_hc -- --nocapture` runs them and prints the values. They look at the circuit alone. The
[next section](#with-its-firmware) adds the firmware. The
models are our own, from the datasheets ([`models/parts.lib`](models/parts.lib)). **Nothing was measured on a real board**, and nothing gets warm
in a simulation.

| Test | What it shows |
|---|---|
| [`measurement.rs`](tests/measurement.rs) | The factors in the devicetree of the original firmware fit the dividers and the shunts. The ADC reaches 95 V, 38 V, ±20.5 A of the inductor and 41 A of the load. |
| [`half_bridge.rs`](tests/half_bridge.rs) | The converter at 70 kHz and 20 A: from 60 V to 26 V the two MOSFETs lose 3.6 W and 1.5 W. C1 and C2 get about 5 A of ripple each, and are for 2.75 A. |
| [`supply.rs`](tests/supply.rs) | The supplies of 3.3 V and 12 V from the battery and from the panel alone, the charge pump, and the switch of the load. While the load is off, two things are not as intended. |
| [`models.rs`](tests/models.rs) | The model of the power MOSFETs in the circuits that its datasheet measures with: resistance, gate charge, body diode. |

[`differences.md`](differences.md#found-by-the-simulations) has what the simulations found. Assumed, as no document has it: the inductance of the
tracks between the MOSFETs (10 nH), the resistance of the winding of L1 (5 mΩ), and 50 mA for all that needs 3.3 V. The losses of the core of
L1 are not included.

## With its firmware

The [firmware of the original](https://github.com/LibreSolar/charge-controller-firmware) runs on the RTOS Zephyr. Here it runs together with the
circuit, **without a change in its C code**: Zephyr can build it for this computer (`native_sim`), and it has emulated
drivers for its own tests. Each millisecond it gets the codes of the ADC from the circuit, and sets the duty cycle of the converter
and the switch of the load. Its own `main` and control thread decide what to do.

| Scenario in [`closed_loop.rs`](firmware/tests/closed_loop.rs) | What happens |
|---|---|
| sun, then a cloud | It finds 99 % of the 251 W of the panel within 5 s of its start, and more than 99.5 % on average later. After the cloud it finds the new maximum. |
| a panel for 28 A | The current stays between 19.6 A and 20.4 A. The ADC reaches only 20.48 A. |
| the battery gets full | 14.4 V until the current is small, then 13.8 V, at which the panel supplies the load. |
| the battery is disconnected at 18 A | The converter is off after 6 ms. The voltage gets up to 17.4 V. |
| the battery is empty at night | The load is switched off at 11.2 V with 11 A, which stands for 11.7 V without a current. |
| a short circuit of the load | At 377 A it is off after 3 ms. At 202 A from a better battery the fuse melts first, after 27 ms. |
| the upper MOSFET is broken and conducts | The firmware finds it, and melts the fuse with the lower MOSFET 22 s later. **It does not find it if the MOSFET is already broken when the firmware starts.** |

[`differences.md`](differences.md#found-with-the-firmware) has more about the last two.

The emulated drivers have no pins, so a wrong wire at the microcontroller would not show in these. [Another test](firmware/tests/pins.rs) compares the 30 pins in the
devicetree of the original with the nets of the board, and lists the pins that the board connects and the devicetree does not have.

What this took, in lines with comments:

| Code | Lines |
|---|---|
| the C code of the application, without the headers, its drivers and Zephyr | 4074 |
| **changed in it** | **0** |
| the values to exchange with the simulation ([`link.c`](firmware/glue/link.c)) | 63 |
| the connection for them ([`link_host.c`](firmware/glue/link_host.c), [`link_host.h`](firmware/glue/link_host.h)), an unmodified copy from the examples of cuprite_wire | 88 |
| the devicetree of the board with emulated drivers ([`board.overlay`](firmware/glue/board.overlay)), nearly all from the original | 135 |
| settings, and the files for the build of Zephyr (the rest of [`glue/`](firmware/glue/)) | 26 |
| the versions, the download and the build ([`west.yml`](firmware/west.yml), [`requirements.txt`](firmware/requirements.txt), [`build.py`](firmware/build.py)) | 85 |
| the process of the firmware as a part of the circuit ([`lib.rs`](firmware/src/lib.rs)) | 204 |

To run it, with Python's `venv`, git and gcc. This downloads about 750 MB, so `cargo test` leaves these tests out, and
[a workflow of its own](../.github/workflows/firmware.yml) runs them in CI:

```sh
python3 -m venv out/venv && source out/venv/bin/activate
pip install -r mppt_2420_hc/firmware/requirements.txt
python3 mppt_2420_hc/firmware/build.py          # writes to out/mppt_2420_hc/firmware/
export MPPT_FIRMWARE="$PWD/out/mppt_2420_hc/firmware/build/zephyr/zephyr.exe"
cargo test -p mppt_2420_hc_firmware -- --ignored --nocapture
```

What it does not show:

- The panel, the battery and the fuse are assumed, with their values in `Bench`. The battery is much smaller than a real one, so that it is
  full within seconds instead of hours. The currents of the short circuits, and when the fuse melts, follow from these values.
- The converter is averaged over its periods. A MOSFET that breaks while the other one switches is not simulated.
- The drivers for the STM32 are not in it, nor are its interrupts and the time that the code takes. The ADC is read each millisecond, as
  on the board. The firmware always gets 25 °C.
- The 3.3 V are ideal. On the board the microcontroller may lose its supply in a short circuit, or when the fuse melts.

### Two ways to run a firmware in C

The [reflow hot plate](../reflow_hot_plate/README.md#the-c-firmware-as-it-is) of this repository runs its original firmware too, in another way.
In both, no line of the original is changed:

| | Hot plate | Charge controller |
|---|---|---|
| The firmware | 2623 lines, on the libraries of ST, without an RTOS | 4074 lines, on Zephyr, with threads |
| In place of the hardware | stand-ins for the libraries of ST, which we wrote | the emulated drivers of the original and `native_sim` of Zephyr, chosen in the devicetree |
| Runs as | a shared library in the test, with a stack of its own for `main` | a process of its own, which `FirmwareProcess` of cuprite_wire starts and connects |
| Its time | goes on where `main` waits; our code calls the interrupts | is the simulated clock of Zephyr, which runs the threads and timers |
| A new start | a new copy of the library | a new process |
| The test sees | each variable and function of the C code that is not `static` | what `link.c` sends |
| Lines to connect it | 612: 206 of stand-ins, 37 for the build, 369 in Rust | 601: 161 of devicetree and settings, 151 in C, of which 88 are copied from cuprite_wire, 85 for the build, 204 in Rust |
| Needs | gcc | gcc, Python and a download of about 750 MB |

- **The effort is about the same, but it is for other things.** For the hot plate it was code: each function of the libraries that the firmware
  calls, and the order of the interrupts. For the charge controller it was mostly settings, and to find those that make it behave as on the
  board. Two of them were easy to miss: without `ls-fuse` in the devicetree the protection against a broken MOSFET is not built, and
  the steps of the duty cycle are three times as large on the board as in a build for another chip.
- **It was this easy because the original has the emulated drivers**, for its own tests. Without them we would have had to write drivers for
  the ADC, the half bridge and the switch of the load.
- The way of the hot plate suits a small firmware without an RTOS: nothing is downloaded, and it runs with every `cargo test`.
  With an RTOS, let the RTOS do the work: its kernel, its threads and its settings storage run here without any code of ours.
- Neither tests the drivers for the real chip, nor how long the code takes.

The scanner card of this repository runs the design of an FPGA in its circuit: its README
[compares that with these two](../scan2000_ssr/README.md#compared-with-a-firmware-in-c).

## Schematic or code?

**The code was better for**

- circuits that occur twice. The dividers for the two voltages are one block with another resistor (`Voltage`), and so are the
  two LEDs (`StatusLed`). In the schematic they are drawn twice.
- the connections of the microcontroller. One table in [`src/mcu.rs`](src/mcu.rs) says which pin has which signal, by its
  function: `measurements.i_load_fast`. In the schematic the signals have partly the names of the peripherals (`TIM8_CH2` for the clock of the
  charge pump).
- the parts of a variant. `Config` marks the parts for boards with CAN or with the supply from the panel, and a type has
  it for all its parts. In the schematic it is a field of each symbol, and R11 lacks it.
- running the firmware with the circuit. The tests use the blocks that make the netlist, so the dividers, the amplifiers and the switch of the
  load are those of the board. What happens with a broken MOSFET or a battery that is disconnected is a parameter of a test.

**The schematic was better for**

- the power stage. The way of the current from the panel over the MOSFETs, the inductor and the shunt to the battery is a line on the
  sheet. In the code it goes through four blocks and [`src/lib.rs`](src/lib.rs).
- notes at their place, such as the winding of the inductor and the calculation at the comparator. The code has comments,
  but no picture beside them.

## License

CERN-OHL-W-2.0, as the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, how the schematics were converted, and what is
not included.
