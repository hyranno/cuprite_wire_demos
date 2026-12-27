# Linear laboratory power supply, in Rust

The [laboratory power supply for 0–30 V and 0–3 A](https://github.com/pmatecki97/linear-lab-psu-0-30v-3a) of Paweł
Matecki (Rev 1.1), rewritten with [cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.10.0. It holds the voltage
(CV) until the load draws more than the current that is set, and then holds the current (CC).

**This is an unofficial rewrite, not made or endorsed by Paweł Matecki.** Nobody has built or measured a board from it.
To make the supply, use the original, with its bill of materials: **the value of R20 in the schematic is most likely wrong**
(see below). It is connected to a mains transformer, and its pass transistor can dissipate 90 W.

## What is the same, and what is not

All 55 parts in the netlist of the original are here, with the same references, values, footprints, flags and connections.
There is no difference. CI compares the netlist with that of the original and fails at any.

[`differences.md`](differences.md) has what looked odd to us in the original and was kept. The most important: R20 is 2.2 kΩ in
the schematic and on the board, but 56 kΩ in the bill of materials, the calculations and the simulation of the author.
With 2.2 kΩ the output ends at 11 V, not at 31 V.

## Where to look

| Part of the schematic | Code |
|---|---|
| the rectifier and the charge pump for -5.1 V | [`src/supply.rs`](src/supply.rs) |
| the reference of 10.2 V (U1) | [`src/reference.rs`](src/reference.rs) |
| the current loop (U2) and its LED | [`src/current_loop.rs`](src/current_loop.rs) |
| the voltage loop (U3) | [`src/voltage_loop.rs`](src/voltage_loop.rs) |
| the transistors, the shunt and the output | [`src/output.rs`](src/output.rs) |
| the connectors | [`src/connectors.rs`](src/connectors.rs) |
| the wires between them | [`src/lib.rs`](src/lib.rs) |

[`src/parts.rs`](src/parts.rs) declares the part types. The commands are in the [README of the repository](../README.md).
There are no simulations yet.

## Schematic or code?

**The code was better for**

- telling the two grounds apart. The negative output is not GND: the shunt is between them. In the code they are the ports
  `out_neg` and `gnd`, and each block takes only those it needs: the reference and the voltage loop do not have `gnd`.
- the functions of the parts. The names say which resistor is the upper one of a divider, or which diode lets the
  current loop take over. In the schematic they are only R20 and D9.

**The schematic was better for**

- seeing a small analog circuit at once. It fits on one sheet, and how the two loops meet at D9 is
  visible there. In the code it is spread over three files.

## License

CERN-OHL-P-2.0, as the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, and what is not included.
