# Soil moisture sensor on a coin cell, in Rust

The [b-parasite](https://github.com/rbaron/b-parasite) of rbaron (rev 2.0.0), rewritten with
[cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.13.0. It is a small board that is stuck into the soil of a plant. It measures the
moisture of the soil, the temperature and humidity of the air and the light, sends the values over Bluetooth, and sleeps
until the next time, on a CR2032.

**This is an unofficial rewrite, not made or endorsed by rbaron.**
Nobody has built or measured a board from it. To make the sensor, use the original.

## What is the same, and what is not

All 29 parts in the netlist of the original are here, 8 test pads included, with the same references, values, flags, order numbers and connections.
The footprint of the two buttons has the name of its library here, which the schematic lacks and the board of the original has.
CI compares the netlist with that of the original and fails at any other difference.

[`differences.md`](differences.md) has what looked odd to us in the original and was kept, such as a GND of the module that is not
connected.

[`models/parts.lib`](models/parts.lib) has the models for the simulations. The commands are in the [README of the repository](../README.md).

## Where to look

| Part of the schematic | Code |
|---|---|
| Parasitic capacitor sensing, Fast discharge | [`src/soil.rs`](src/soil.rs) |
| Temperature and humidity sensor | [`src/climate.rs`](src/climate.rs) |
| Light sensor | [`src/light.rs`](src/light.rs) |
| nRF52 module, LED, the two buttons, most test pads | [`src/mcu.rs`](src/mcu.rs) |
| Battery clip, and how the blocks are connected | [`src/lib.rs`](src/lib.rs) |

The names in the code tell the function of a part. [`refs.toml`](refs.toml) has the reference of each in the original.

## How it works

- **The cell supplies everything directly.** There is no regulator, so all voltages follow that of the cell.
- **Moisture.** The copper at the tip of the board is a capacitor, and wet soil makes it larger. The microcontroller charges it with a
  PWM of 500 kHz through 10 kΩ. The larger the capacitor, the lower the voltage that it reaches in the 1 µs that the PWM is high. A
  diode and 1 nF hold this peak for the ADC, and a transistor empties the electrode while the PWM is low.
- **Light.** A pin of the microcontroller supplies the phototransistor, so it takes no current during the sleep.
- **Temperature and humidity.** An SHTC3 on I2C, which is always supplied and has a sleep mode of its own.

## Simulations

The tests in [`tests/`](tests/) simulate the circuit with ngspice, each block alone and without the firmware. **We measured nothing**: what is
compared is what the author and the users of the original measured. We wrote the models from datasheets, for 25 °C.
`cargo test -p b_parasite -- --nocapture` prints the values.

### Moisture

The firmware has two formulas from measurements of the author, for the reading of the ADC in the air and in water, by the voltage of the cell.
The capacitance of the electrode is in no drawing. So we took the one that gives the author's reading at 3.0 V, and **compared the
other voltages, which nothing was fitted to**:

| Voltage of the cell | Air (28.5 pF), here | Author | Water (466 pF), here | Author |
|---|---|---|---|---|
| 3.0 V | fitted | 526 | fitted | 151 |
| 2.8 V | 521 | 522 | 154 | 154 |
| 2.6 V | 514 | 517 | 157 | 159 |
| 2.4 V | 507 | 510 | 162 | 164 |
| 2.2 V | 499 | 502 | 167 | 170 |
| 2.0 V | 489 | 493 | 174 | 178 |

- **The circuit explains why the two curves go in opposite directions.** The ADC measures relative to the voltage of the cell. In the air, the voltage that
  the diode loses counts more with a low cell, and the reading falls. In water, what is left on the electrode counts more: the transistor empties it only
  to 0.55 V, its base-emitter voltage. The reading rises.
- The transistor makes the range larger. Without it the electrode in water stays above 1.3 V, and the reading there is 288 instead of 151.
- **The percentage is not the share of the capacitance.** The firmware draws a straight line between air and water. A tenth of the capacitance that water adds shows
  as 33 %, a quarter as 63 %, a half as 85 %. How the capacitance follows the moisture of the soil is another question, which is not
  simulated.
- The sensor takes 49 µA (air) to 121 µA (water) from the cell, for 30 ms at each measurement. Between them the pin is low, and it takes nothing. A
  pin that stays high would take 2.6 µA, nearly as much as the 3.09 µA that the author measured for the whole board in its sleep.

Assumed: the electrode is a capacitor to GND, with up to 200 Ω of water in series, and the pin is a resistor of 100 Ω to 400 Ω (1 mA to 4 mA at 0.4 V in
the datasheet). In this range the fitted capacitances change, to between 28 pF and 29 pF and between 463 pF and 545 pF. The readings at the other voltages
stay within 5 of the author's.

### Light

| | White light | Incandescent lamp |
|---|---|---|
| 1000 lx are shown as | 420 lx | 1450 lx |
| One step of the ADC | 50 lx | 14 lx |

- The sensor is most sensitive to red, so the number depends on the light. The author's constant, 3.59 mA at 10 000 lx, is between
  the two, and a comment in the firmware says that a calibration with a light meter would be better.
- The highest number depends on the cell: about 10 700 lx at 3 V and 6 700 lx at 2 V. The sensor, its resistor and the pin that supplies it share the
  voltage.
- It has settled 0.2 ms after the pin turns it on. The firmware waits for 10 ms.

### The end of the cell

A [user of the original](https://github.com/rbaron/b-parasite/issues/149) writes that the boards usually stop at about 2.6 V, because the cell cannot supply the peaks of the radio
any more. The chip itself works down to 1.7 V, and resets itself at 1.6 V. We took the highest current that the author measured,
17.6 mA, three times for 376 µs, and looked for the resistance inside of the cell at which 2.6 V fall to 1.6 V:

| Capacitor added at the supply | The current stays the same | The power stays the same |
|---|---|---|
| none | 57 Ω | 30 Ω |
| 4.7 µF | 65 Ω | 35 Ω |
| 22 µF | 890 Ω | 100 Ω |
| 47 µF | 1600 Ω | 810 Ω |

The chip has a converter, which takes more current from a lower voltage. The real limit is between the two columns.

- **The report fits a cell that is nearly empty.** In a [test of Texas Instruments](https://www.ti.com/lit/pdf/swra349), a cheap CR2032 had 10 Ω to 15 Ω for its first
  90 mAh, 30 Ω after 126 mAh and 45 Ω after 138 mAh. The board stops while the cell still has some charge.
- **47 µF would let it use more of the cell.** The test of Texas Instruments found the same with 100 µF: over 40 % more from the worst cells. The leakage of
  such a capacitor is not simulated. It adds to a sleep of 3 µA, so it matters which one it is.
- The 100 nF on the board do nothing for such a peak. We do not know the capacitors inside the module.
- It does not explain everything. Another user saw boards stop below 2.6 V [on a laboratory supply](https://github.com/rbaron/b-parasite/issues/79#issuecomment-1647139261), which has no such
  resistance. The author did not expect that, and measures down to 2.0 V.

Assumed: the cell is a voltage with a resistance, and the radio is on for the length of the longest advertisement on each of the three channels. The smaller currents
around the peaks are left out.

## Schematic or code?

**The code was better for**

- the supplies and the signals of the sensors. What a sensor needs from the microcontroller is one type (`Soil`, `Light`, `I2c`), and the three connections
  are three lines in `lib.rs`. In the schematic they are labels, which have to be searched on the sheet.
- the name of a footprint. One without its library, as that of the buttons in the schematic, does not compile.
- ERC. In the symbol of the original all pins of the module are bidirectional, its supplies too, so KiCad cannot tell whether it is supplied. Here the symbol has
  the types of the manual.

**The schematic was better for**

- this size. 29 parts fit on one sheet, in frames with a title, and the sheet is read in a minute. The code is seven files.
- the analog part. That the diode, the capacitor and the resistor are a peak detector is seen in the drawing. In the code it has to be said in
  a comment.

## License

CC-BY-SA-4.0, as the hardware of the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, and what is not included.
