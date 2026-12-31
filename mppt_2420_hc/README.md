# Solar charge controller, in Rust

The [MPPT 2420 HC](https://github.com/LibreSolar/mppt-2420-hc) of Libre Solar (Rev 0.2.3, by Martin Jäger), rewritten with
[cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.12.0. It charges a battery of 12 V or 24 V from a solar panel of up to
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

`cargo test -p mppt_2420_hc -- --nocapture` runs them and prints the values. They look at the circuit alone, without the firmware. The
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

## Schematic or code?

**The code was better for**

- circuits that occur twice. The dividers for the two voltages are one block with another resistor (`Voltage`), and so are the
  two LEDs (`StatusLed`). In the schematic they are drawn twice.
- the connections of the microcontroller. One table in [`src/mcu.rs`](src/mcu.rs) says which pin has which signal, by its
  function: `measurements.i_load_fast`. In the schematic the signals have partly the names of the peripherals (`TIM8_CH2` for the clock of the
  charge pump).
- the parts of a variant. `Config` marks the parts for boards with CAN or with the supply from the panel, and a type has
  it for all its parts. In the schematic it is a field of each symbol, and R11 lacks it.

**The schematic was better for**

- the power stage. The way of the current from the panel over the MOSFETs, the inductor and the shunt to the battery is a line on the
  sheet. In the code it goes through four blocks and [`src/lib.rs`](src/lib.rs).
- notes at their place, such as the winding of the inductor and the calculation at the comparator. The code has comments,
  but no picture beside them.

## License

CERN-OHL-W-2.0, as the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, how the schematics were converted, and what is
not included.
