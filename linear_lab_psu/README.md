# Linear laboratory power supply, in Rust

The [laboratory power supply for 0–30 V and 0–3 A](https://github.com/pmatecki97/linear-lab-psu-0-30v-3a) of Paweł
Matecki (Rev 1.1), rewritten with [cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.13.0. It holds the voltage
(CV) until the load draws more than the current that is set, and then holds the current (CC).

**This is an unofficial rewrite, not made or endorsed by Paweł Matecki.** Nobody has built or measured a board from it.
To make the supply, use the original, with its bill of materials: **the value of R20 in the schematic is most likely wrong**
(see below). It is connected to a mains transformer, and its pass transistor can dissipate 90 W.

## What is the same, and what is not

All 55 parts in the netlist of the original are here, with the same references, values, footprints, flags and connections.
There is no difference. CI compares the netlist with that of the original and fails at any.

[`differences.md`](differences.md) has what looked odd to us in the original and was kept. The most important: R20 is 2.2 kΩ in
the schematic and on the board, but 56 kΩ in the bill of materials, the calculations and the simulation of the author.
With 2.2 kΩ the output ends at 11 V, not at 31 V, and the voltage loop may oscillate (see the simulations).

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

[`src/parts.rs`](src/parts.rs) declares the part types, and [`models/parts.lib`](models/parts.lib) has the models for the
simulations. The commands are in the [README of the repository](../README.md).

## Simulations

The tests in [`tests/`](tests/) simulate the whole board on a transformer with ngspice, and compare it with the
[verification report](https://github.com/pmatecki97/linear-lab-psu-0-30v-3a/blob/3e73d85216523c99861ef4eda9b9acf1732c07b8/docs/verification_report.pdf)
of the author, who calculated the values, simulated them with LTspice and measured some on a prototype. **We measured
nothing.** We wrote the models from the datasheets; `models/parts.lib` says what they leave out, above all the heat.
`cargo test -p linear_lab_psu -- --nocapture` prints the values.

All values are with 56 kΩ for R20, unless noted: the author's are too.

| | Calculated | LTspice | Measured | Here |
|---|---|---|---|---|
| Unregulated bus, no load | about 35 V | 34.5 V | 34.43 V | 34.4 V |
| Negative supply | -5.10 V | -5.10 V | -5.15 V | -5.2 V |
| Reference | 10.20 V | 10.20 V | 10.00 V | 9.8 V (9.2 V to 10.4 V) |
| Highest output, no load | 31.3 V | 31.2 V | 30.88 V | 30.8 V, with a reference of 10.0 V |
| Lowest output | 0 V | below 0.01 V | 0.003 V | 0.004 V |
| Bus at 1.7 A | about 29.8 V | 29.46 V | 30.64 V | 29.3 V; 29.9 V with the mains voltage of the prototype |
| Its ripple at 100 Hz | | 2.48 V | | 2.6 V |
| Ripple of the output at 1.7 A | below 1 mV | 0.12 mV | | 0.14 mV |
| Load from 0.1 A to 1.6 A and back | stable | -190 mV, +210 mV | | -179 mV, +205 mV |
| Current limit set to 1.77 A: peak | | 1.90 A | | 1.88 A |
| 2N3055 in a short circuit | 90 W | 80.5 W, peak 89.1 W | | 83.8 W, peak 93.0 W |
| Highest current limit | 3.30 A | not given | not given | **3.9 A** |
| Highest output at 3 A | 22 V to 23 V | not given | not given | **19.8 V** |

Where they differ, or the report does not have it:

- **With R20 as in the schematic, the voltage loop can oscillate.** Besides ending at 11.0 V, it oscillates here by
  0.9 V at 1.6 A if the output capacitor C9 has no series resistance, as in the simulation of the author. With 0.1 Ω it is
  stable. A real electrolytic capacitor of 47 µF usually has more than that, so a board may well work; but the loop was
  designed for 56 kΩ. With 56 kΩ it is stable in all cases that we tried.
- **The current limit goes up to 3.9 A.** The calculation has the reference 10.2 V above GND. It is 10.2 V above the negative
  output, which the shunt lifts by 0.47 V for each ampere, so the limit rises with the current. At 3.9 A the
  shunt, a 5 W part, gets 7.1 W. The nominal 3 A is at about four fifths of the knob.
- At 3 A the output holds only 19.8 V without ripple (22.9 V at 2 A, 26.3 V at 1 A). The calculation starts
  from the lowest voltage of the bus; the op-amp, the two transistors and the shunt need more of it. How much depends on the
  transformer.
- The step of the load is not critically damped. After 1.6 A to 0.1 A the output goes 188 mV below its voltage
  before it settles, within 0.33 ms. The plot of the author shows it too. The phase margin is 53° at 1.7 A, and lower with less
  load: 36° at 0.1 A. Series resistance in C9 makes it larger.
- The reference is lower than calculated: a BZX55C5V1 has its 5.1 V at 5 mA, and gets 1 mA here. The prototype
  shows it too. In the comparisons with LTspice we took a diode that gives 10.2 V.

### Are the parts large enough?

[`tests/stress.rs`](tests/stress.rs) compares every part with its maximum ratings: those of the bill of materials for the
resistors and capacitors, those of the datasheets for the semiconductors (`ratings` in [`src/parts.rs`](src/parts.rs)).
Only the LED has none, as the original does not say which one it is. The transformer gives the 26.0 V of the prototype.

| Part | Quantity | Rating | No load | 3 A at 12 V | Short circuit, 3.9 A |
|---|---|---|---|---|---|
| RS1 | power | 5 W | 0 W | 4.2 W | **7.1 W** |
| U2, U3 | supply | 44 V, recommended 36 V | **40.5 V** | 35.0 V | 34.1 V |
| D1 to D4 | current, RMS | 4.7 A (3 A on average) | below 0.1 A | 3.7 A | 4.6 A |
| 2N3055 | power | 115 W, with the case at 25 °C | 0 W | 41 W | 86 W |
| R2 | power | 0.5 W | 0.36 W | 0.31 W | 0.29 W |

Everything else stays below its rating.

- **RS1 is the only part over its maximum**, and only above the nominal 3 A. The test accepts just this one: another
  part over its rating fails it.
- **U2 and U3 have no margin for a high mains voltage.** 40.5 V is below the 44 V that destroy an OP07, which the author
  checked, but above the 36 V that the datasheet of TI recommends at most. With 10 % more from the mains they get 44.2 V.
- The ratings do not say that the heatsinks are large enough. No heatsink holds the case of the 2N3055 at 25 °C; the author
  derates it to 50 W for continuous use, and a short circuit gives more.
- C1 gets a ripple current of 4.2 A RMS at 3 A. The bill of materials has only its capacitance and voltage, so this is not
  checked: compare it with the datasheet of the capacitor.

## Schematic or code?

**The code was better for**

- telling the two grounds apart. The negative output is not GND: the shunt is between them. In the code they are the ports
  `out_neg` and `gnd`, and each block takes only those it needs: the reference and the voltage loop do not have `gnd`.
- trying another value. The tests run the same circuit with both values of R20, and the netlist for the board comes from it
  too. In the original the schematic and the LTspice file are drawn separately, and R20 differs between them.
- the functions of the parts. The names say which resistor is the upper one of a divider, or which diode lets the
  current loop take over. In the schematic they are only R20 and D9.

**The schematic was better for**

- seeing a small analog circuit at once. It fits on one sheet, and how the two loops meet at D9 is
  visible there. In the code it is spread over three files.

## License

CERN-OHL-P-2.0, as the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, and what is not included.
