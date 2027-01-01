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

There are no simulations yet.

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
