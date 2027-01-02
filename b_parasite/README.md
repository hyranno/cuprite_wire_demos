# Soil moisture sensor on a coin cell, in Rust

The [b-parasite](https://github.com/rbaron/b-parasite) of rbaron (rev 2.0.0), rewritten with
[cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.13.1. It is a small board that is stuck into the soil of a plant. It measures the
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

The tests in [`tests/`](tests/) simulate the circuit with ngspice, each block alone and without the firmware, which has [its own section](#with-its-firmware). **We measured nothing**: what is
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
- **A user has tried it.** A board [started again and again](https://github.com/rbaron/b-parasite/issues/209#issuecomment-2299335768) with a weak cell, whose voltage fell below 2 V
  when it sent. 100 µF at the supply ended this.
- The 100 nF on the board do nothing for such a peak. We do not know the capacitors inside the module.
- It does not explain everything. Another user saw boards stop below 2.6 V [on a laboratory supply](https://github.com/rbaron/b-parasite/issues/79#issuecomment-1647139261), which has no such
  resistance. The author did not expect that, and measures down to 2.0 V.

Assumed: the cell is a voltage with a resistance, and the radio is on for the length of the longest advertisement on each of the three channels. The smaller currents
around the peaks are left out.

## With its firmware

The [firmware of the original](https://github.com/rbaron/b-parasite/tree/bf15ebdea04510444007a2cd30b709951ef62fd7/code/samples/ble) runs on the RTOS
Zephyr. Here it runs together with the whole board, **without a change in its C code**: it wakes up, measures the soil, the light and the air in the
circuit, sends the values and sleeps again. With a quarter of the capacitance of water, white light of 1000 lx and 25 °C it sends 61 %,
414 lx and 24.99 °C. The circuit alone gives 63 % and 420 lx, before the steps of the ADC.

**The firmware tells what is on and when, and the datasheets tell what that takes.** So the current of the cell can be divided among its causes, and
compared with the three pictures that the author made with a power profiler:

| | Here | Author | |
|---|---|---|---|
| asleep | 2.99 µA | [3.09 µA](https://github.com/rbaron/b-parasite/blob/bf15ebdea04510444007a2cd30b709951ef62fd7/code/samples/ble/media/power-profile/sleep.png) | from the datasheets only |
| sending every 30 ms, average | 807 µA | [807 µA](https://github.com/rbaron/b-parasite/blob/bf15ebdea04510444007a2cd30b709951ef62fd7/code/samples/ble/media/power-profile/broadcasting-30.png) | **fitted**; 595 µA from the datasheets only |
| a whole wake-up, sending every 100 ms | 318 µC | [370 µC](https://github.com/rbaron/b-parasite/blob/bf15ebdea04510444007a2cd30b709951ef62fd7/code/samples/ble/media/power-profile/broadcasting-100.png) | with the value fitted at 30 ms |
| highest current | 16.4 mA | 16.6 mA and 17.6 mA | from the datasheet only |

- **The sleep is the microcontroller, 2.69 µA, and the temperature sensor, 0.3 µA.** The rest of the board takes nothing. Most of the 2.69 µA is for keeping all of the
  RAM, 256 kB: the chip without it takes 1.4 µA less.
- **The fitted value is the time that the CPU works for each advertisement, 2.24 ms.** No datasheet has it. It stands for the whole Bluetooth stack, which does not run
  here, and for the start of the crystal of the radio.
- **The 52 µC that are missing at 100 ms are probably the PWM.** The datasheet has no current for it, so we took that of a timer, 0.6 mA. The picture of the author
  shows about 3 mA in these 30 ms. With that it would be 391 µC. We do not know why the PWM takes so much.

One wake-up with the default settings takes 852 µC:

| What | Charge |
|---|---|
| sending, 29 times on three channels | 537 µC |
| the CPU, for these advertisements | 214 µC |
| the start of the transmitter | 63 µC |
| the PWM and the sensors (the circuit of the soil, the light, the SHTC3) | 29 µC |
| the CPU, for the rest, and its sleep in between | 9 µC |

### How long a cell lasts

With 600 s of sleep the average is 4.4 µA, and **68 % of it is the sleep**. That is 5.2 years for the 200 mAh with which the author calculates "well over two
years". What makes it shorter:

- **The cell stops the board before it is empty.** With [30 Ω inside, after 126 mAh](#the-end-of-the-cell), it may already be over: 3.3 years.
- The author [later measured 3.6 µA](https://github.com/rbaron/b-parasite/issues/202) in the sleep. With that it is 4.6 years, or 2.9 with 126 mAh.
- The self-discharge of the cell and the cold are not in these numbers.

Sending for half a second instead of one would save about 15 %. Keeping less RAM would save up to 31 %, if the firmware needed none of it. The
author's firmware for Zigbee [turns off the RAM that it does not use](https://github.com/rbaron/b-parasite/blob/bf15ebdea04510444007a2cd30b709951ef62fd7/code/samples/zigbee/src/main.c#L325), this one does not.

### What it took

| Code | Lines |
|---|---|
| the C code of the firmware, without headers and Zephyr | 650 |
| **changed in it** | **0** |
| drivers for the ADC, the PWM, the I2C and the pins, which ask the simulation ([`soc.c`](firmware/glue/soc.c), [`soc.h`](firmware/glue/soc.h)) | 208 |
| the four functions of Bluetooth that the firmware calls ([`bluetooth.c`](firmware/glue/bluetooth.c)) | 41 |
| the connection to the simulation ([`link_host.c`](firmware/glue/link_host.c), [`link_host.h`](firmware/glue/link_host.h)), an unmodified copy from the examples of cuprite_wire | 88 |
| the devicetree of the board ([`board.overlay`](firmware/glue/board.overlay)), mostly from the original | 128 |
| settings, and the files for the build of Zephyr (the rest of [`glue/`](firmware/glue/)) | 61 |
| the versions, the download and the build ([`west.yml`](firmware/west.yml), [`requirements.txt`](firmware/requirements.txt), [`build.py`](firmware/build.py)) | 78 |
| the microcontroller and the temperature sensor in the circuit, with their currents ([`lib.rs`](firmware/src/lib.rs)) | 477 |

The [charge controller](../mppt_2420_hc/README.md#with-its-firmware) of this repository exchanges its values each millisecond. This firmware asks only when it uses the
hardware or goes to sleep, 33 times in 3.5 s. So the length of a sleep does not matter, and a run takes 18 s, nearly all for the 15 000 periods of the PWM.

The pins are only numbers there, so a wrong wire at the microcontroller might not show. [Another test](firmware/tests/pins.rs) compares the pins in the devicetree
of the original with the nets of the board, and with those that the simulation uses.

To run it, with Python's `venv`, git and gcc. This downloads about 650 MB, so `cargo test` leaves these tests out, and
[a workflow of its own](../.github/workflows/firmware.yml) runs them in CI:

```sh
python3 -m venv out/venv && source out/venv/bin/activate
pip install -r b_parasite/firmware/requirements.txt
python3 b_parasite/firmware/build.py          # writes to out/b_parasite/firmware/
export PARASITE_FIRMWARE="$PWD/out/b_parasite/firmware"
cargo test -p b_parasite_firmware -- --ignored --nocapture
```

What it does not show:

- The currents are typical values at 3 V and 25 °C. They do not change with the voltage of the cell here. The cell is new: 3.0 V and 15 Ω.
- Assumed: the CPU works 0.2 ms each time that it wakes up, and the I2C takes as much as a slow timer. Both hardly matter. The radio starts with 5.2 mA, the value for
  a lower power.
- The stack may choose an interval between the limits of the firmware. We took the shortest, as in the pictures of the author.
- The author does not tell the voltage for the pictures.

## Schematic or code?

**The code was better for**

- the supplies and the signals of the sensors. What a sensor needs from the microcontroller is one type (`Soil`, `Light`, `I2c`), and the three connections
  are three lines in `lib.rs`. In the schematic they are labels, which have to be searched on the sheet.
- the name of a footprint. One without its library, as that of the buttons in the schematic, does not compile.
- ERC. In the symbol of the original all pins of the module are bidirectional, its supplies too, so KiCad cannot tell whether it is supplied. Here the symbol has
  the types of the manual.
- asking where the charge of the cell goes. The firmware runs with the blocks that make the netlist, so what the pins give to the sensors is the current of
  the circuit on the board. Another capacitance in the soil, or another interval between the advertisements, is one value in a test.

**The schematic was better for**

- this size. 29 parts fit on one sheet, in frames with a title, and the sheet is read in a minute. The code is seven files.
- the analog part. That the diode, the capacitor and the resistor are a peak detector is seen in the drawing. In the code it has to be said in
  a comment.

## License

CC-BY-SA-4.0, as the hardware of the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, and what is not included.
