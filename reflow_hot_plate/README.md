# Reflow hot plate, in Rust

The [reflow hot plate](https://github.com/ikajdan/reflow-hot-plate) of Ignacy Kajdan, a small heated plate with an
STM32 to solder boards, rewritten with [cuprite_wire](https://github.com/hyranno/cuprite_wire) 0.13.1.

**This is an unofficial rewrite, not made or endorsed by Ignacy Kajdan.** Nobody has built or measured a board from it. To
make the hot plate, use the original.

The original has three boards:

| Board | Code | Parts |
|---|---|---|
| control board | [`src/control_board/`](src/control_board/), a file for each block | 123 |
| front panel | [`src/front_panel.rs`](src/front_panel.rs) | 17 |
| heatbed | [`src/heatbed.rs`](src/heatbed.rs) | 6 |

## What is the same, and what is not

The parts of the three boards have the same references, values, footprints, order numbers and connections as in the
original. [`differences.md`](differences.md) explains a flag that differs, and what looked odd to us in the original and was
kept. CI compares the netlist of each board with that of its original, and fails at any other difference.

## The three boards together

In the original, each board is a KiCad project of its own, and nothing there checks the wires between them. Here
`hot_plate` in [`src/lib.rs`](src/lib.rs) connects them: the flat cable, which swaps its ends (contact 1 of the control
board is contact 10 of the front panel), and the two wires of the heater.

[`tests/hot_plate.rs`](tests/hot_plate.rs) runs ERC on all of it. The cable of the original is right. ERC finds a cable that
does not swap its ends (3.3 V on GND), two swapped wires and a broken one. It compares the names that the boards give to a
wire, so

- the five contacts behind the resistors of the control board have names here, which they have not in the original.
- the two wires of the I²C bus have two names each, as the original has `SCL` on one board and `LCD_SCL` on the other.
  `hot_plate` allows these two pairs of names (`allow_board_names`), so ERC still finds the two wires swapped.

The heater is a part between the pads here, outside the boards. On the heatbed alone it is a wire, as in the original
([`differences.md`](differences.md)). The test checks that connecting the boards changes nothing else in them.

## Simulations

The tests in [`tests/`](tests/) simulate the circuit of the PT100, the switch of the heater and the control of the temperature
with ngspice. **We measured nothing**, and the original has no measurements to compare with. We wrote the models from the datasheets;
[`models/parts.lib`](models/parts.lib) says what they leave out, above all the heat.
`cargo test -p reflow_hot_plate --test pt100 --test heater --test closed_loop -- --nocapture --test-threads 1` prints the
values. The last one takes one to a few minutes.

### The PT100

[`tests/pt100.rs`](tests/pt100.rs) calculates the temperature from the voltage as the firmware does, but without the 5 °C
that it adds at the end (`RTD_OFFSET`). The sensor and the converter of the microcontroller are ideal.

| Temperature | Error with exact parts | 95 % of 200 random boards | Worst case |
|---|---|---|---|
| 25 °C | 0.0 °C | -5.1 °C to +5.3 °C | -10.0 °C to +10.5 °C |
| 150 °C | -0.3 °C | -7.4 °C to +7.4 °C | -16.0 °C to +16.4 °C |
| 235 °C | -0.4 °C | -9.7 °C to +9.5 °C | -20.3 °C to +20.7 °C |

- **The circuit is right, but its resistors of 1 % are not exact enough for ±5 °C**, the accuracy that the README of the
  original names. Each of the three in the bridge can move the reading by 3 °C to 6 °C. The 5 °C that the firmware
  adds are not needed with exact parts. They can only be right for the board (and the sensor) that they were found on, and
  another board needs its own value. The error also grows with the temperature, which one offset cannot correct. With
  resistors of 0.1 % the largest part left is the gain of the amplifier, up to 3 °C.
- The three wires work as intended: 1 Ω in each changes the reading by less than 1 °C.
- The filter has its two poles at 482 Hz, and -3 dB at 310 Hz. It lets the 100 Hz of the heater and the 50 Hz of the mains through
  (-0.4 dB and -0.1 dB). The firmware takes the average of 100 samples, which by its settings are 2.8 ms, less than a
  period of either.
- **A broken sensor may not be noticed.** The firmware takes a reading below 1 °C as an open sensor.
  - Wire 1 broken puts the output near 3.3 V, or 690 °C. This does not fit into the 16 bits of the firmware. If it keeps the
    lower ones, which C does not promise, it reads 35 °C to 55 °C.
  - Wire 2 or 3 broken, or a short circuit, puts the output near 0 V. It is noticed only if the amplifiers get below about
    6 mV; the datasheets promise 25 mV, which reads as 4 °C (9 °C with the offset).

  In these cases the firmware still has the thermocouple: it stops if the two differ by more than 20 °C, and otherwise
  uses the higher one.

### The switch of the heater

[`tests/heater.rs`](tests/heater.rs) compares every part with its maximum ratings (`ratings` in
[`src/parts.rs`](src/parts.rs)). The heater is cold (2.74 Ω) and always on, as when the plate starts to heat.

| Part | Quantity | Rating | Here |
|---|---|---|---|
| R34, R35 | power | 0.1 W (assumed: usual for 0603) | **0.14 W** |
| Q2 | current | 56 A, with the case at 100 °C | 8.7 A |
| Q2 | power | 110 W, with the case at 25 °C | 0.5 W |
| U8 | current of the LED | 50 mA | 13 mA to 20 mA |
| D9 | voltage | 100 V | 24 V |

- **R34 and R35 are the only parts over their rating**, if they are usual resistors: the original does not say which ones they
  are. The test accepts just these two.
- The optocoupler has no rank in its order number, so it may pass only 50 % of the current of its LED. The gate then gets 6.8 V
  instead of 11.9 V. This is still enough: Q2 has 0.11 V across it, also with the highest threshold.
- The heater goes on 2 µs after the pin and off 18 µs after it, of a period of 10 ms.
- While the microcontroller is in reset, its pull-up at PB4 cannot switch the heater on.
- The 8.7 A are more than the 5 A of the supply. The simulation has a supply that holds its 24 V.

### The control of the temperature

[`tests/closed_loop.rs`](tests/closed_loop.rs) closes the loop: the firmware switches the heater through the circuit of the
control board, the plate gets hot, and the firmware reads the PT100 through its amplifiers. The firmware is a port of the
C code to Rust, a crate of its own in [`firmware/`](firmware/src/lib.rs). It runs the profile `TS991AX35T4` of the original,
which rises to 237 °C in 200 s.

The firmware knows nothing of the simulation. It is `no_std` and reaches its hardware through the traits of
[`embedded-hal`](https://crates.io/crates/embedded-hal): the MAX6675 as an `SpiDevice`, the PWM as a `SetDutyCycle`. In the
test, `cuprite_wire_embedded_hal` gives it the pins in the circuit, and a model of the MAX6675 answers with the 16 bits of the
real one. The lines of the SPI bus are not in the circuit. We have not built it for the STM32, nor run it there.
The C code itself runs on the same bench, and does the same: see [below](#the-c-firmware-as-it-is).

The bench, with the plate and the model of the MAX6675, is in [`bench/`](bench/src/lib.rs), as the page below and the C code
run it too.

**The heat of the plate is assumed**, as the original has no values for it: 40 J/K (the aluminium alone has 24 J/K), 3 K/W to
the air, and sensors 3 s behind the plate. The resistance of the heater over the temperature is that of the original.
The supply holds its 24 V, although the cold heater takes more than its 5 A.

While the profile rises, from 10 s to 200 s:

| Plate | Shown by the firmware, against the profile | The plate itself |
|---|---|---|
| as assumed | -2 °C to +2 °C | -7 °C to +5 °C |
| 60 J/K, as with a larger board on it | **-11 °C** to +2 °C | -13 °C to +3 °C |
| sensors 6 s behind | -5 °C to +3 °C | -8 °C to **+18 °C** |

- **The controller keeps what it shows within the ±5 °C of the README of the original**, with a plate as assumed. This is
  the reading and not the plate: here the PT100 is exact, so the 5 °C that the firmware adds make the plate colder.
  On a real plate the sensor may be colder than what it measures, which would make up for some of it.
- The heater has about 120 W when it is hot. For the plate of 60 J/K this is not enough: it stays full on and falls behind.
- The controller switches the heater fully on or off most of the time. Its sampling time is 100 in the code (`PID_TS`),
  with an integral that goes from 0 % to 100 % within a few steps.
- The way down is not controlled, as there is no fan. After the 360 s of the profile the firmware says that it is done, and the
  plate still has 84 °C.

What happens when something breaks:

| Fault | The firmware |
|---|---|
| open thermocouple | stops after 1.3 s |
| thermocouple off the plate | stops after 4 s, by the difference to the PT100 |
| wire 1 of the PT100 broken at 8 s | reads about 36 °C, goes on heating with the thermocouple, and stops 7 s later at 79 °C |
| Q2 shorted | notices more than 270 °C, but **cannot switch the heater off**: the plate goes on to 310 °C |

- **The firmware has nothing but Q2 to switch the heater off.** Someone has to do it with the power switch SW2. In the
  simulation the current stays below the 10 A of the fuse F2, so this does not help either. How hot the plate gets depends on the assumed 3 K/W.
- **A board without a fault may stop too.** The firmware allows 20 °C between the sensors, but its own offsets (+5 °C for the
  PT100, -5 °C for the thermocouple) already make 10 °C of them. With the three resistors of the bridge at their limits of
  1 %, it stops after about 2 minutes. Such boards are rare: at 235 °C, 2 of the 200 random ones above read more than 10 °C too high.

### The C firmware, as it is

A firmware in C does not have to be ported to run with the circuit. [`c_firmware/`](c_firmware/src/lib.rs) builds the
[C code of the original](original/firmware/) for the computer that runs the tests. What this took, in lines with comments:

| Code | Lines |
|---|---|
| the C code, 12 files without the headers | 2623 |
| **changed in it** | **0** |
| stand-ins for the libraries of ST, only what this firmware uses ([`hal/`](c_firmware/hal/)) | 206 |
| the build with gcc ([`build.rs`](c_firmware/build.rs)) | 37 |
| loading it, its timers, interrupts and buttons ([`src/lib.rs`](c_firmware/src/lib.rs)) | 299 |
| the pins of the simulated board (`Original` in [`closed_loop.rs`](c_firmware/tests/closed_loop.rs)) | 70 |

Its `main` runs from the reset through the menu, and stops only where it waits for the time
([`host.c`](c_firmware/hal/host.c)). Two tests compare the port with it:

- [`port.rs`](c_firmware/tests/port.rs) gives both the same bits from the two sensors, without a circuit: for the whole
  profile, for faults and for random values. Temperatures, state, target and duty cycle are the same at each run of the
  control loop. This found two mistakes in the port, a square root with too few bits and an overflow above 655 °C.
- [`closed_loop.rs`](c_firmware/tests/closed_loop.rs) puts the C code into the loop: it switches the heater of the simulated
  board and reads its sensors. The port gets the same readings and does the same at each run, for the whole profile and for the
  first three faults above. The shorted Q2 was run with the port only.

What it does not show:

- It is the code of the microcontroller, but not its processor. gcc builds it for the computer, not for a Cortex-M3, and the
  two may differ where C leaves the result open, such as for a number that does not fit.
- The code and its transfers take no time. How long the drawing of the display holds up the main loop is not simulated, nor is
  an interrupt in the middle of the code.
- The set-up of the peripherals by STM32CubeMX is not in it. The periods of the timers are copied into `host.c`, and a mistake in
  the clocks or in the pins would not be found. The watchdog never resets it.
- What it sends to the display and to USB is not looked at.
- A loop that waits for an interrupt without reading the time would never end. The only loop here that does not read it is that of
  `Error_Handler`, for a failed set-up, which is not reached.

The firmware of the solar charge controller runs on an RTOS, and in another way: its README
[compares the two](../mppt_2420_hc/README.md#two-ways-to-run-a-firmware-in-c).

### In a browser

**[Open the page](https://hyranno.github.io/cuprite_wire_demos/reflow_hot_plate/)**, which is built from `main`.

[`web/`](web/) is a page that runs the same loop in a browser: the circuit, the firmware and ngspice as one WebAssembly
module. It draws the target, what the firmware shows and the plate, and the heat capacity, the lag of the sensors and
the faults above can be changed while it runs. In the devcontainer:

```sh
python3 tools/build_web.py                                  # writes out/reflow_hot_plate/web/
node reflow_hot_plate/web/check.mjs out/reflow_hot_plate/web  # runs the module without the page
python3 -m http.server -d out/reflow_hot_plate/web          # then open http://localhost:8000/
```

It runs at up to 5 times real time, or as set. Each edge of the PWM makes ngspice take small steps, so it is
slowest while the firmware switches the heater within its periods of 10 ms (2 to 3 times real time on our computer), and fast while the heater
stays on or off. The page contains ngspice, whose license and those of the other parts are in its `licenses.txt`.

## Where to look

- `original/<board>/` has the schematic of the original.
- `boards/<board>/` has what belongs to one board: its netlist from the original, the snapshot of the rewrite, and
  `refs.toml`, the names in the code with the references of the original.
- [`src/parts.rs`](src/parts.rs) declares the part types, for all boards. Most are from KiCad's libraries; `symbols/` has the
  few symbols that KiCad has not.
- [`firmware/`](firmware/src/lib.rs) is the control of the temperature, ported from C.
- [`original/firmware/`](original/firmware/) is the C code, and [`c_firmware/`](c_firmware/src/lib.rs) builds it for the
  tests, with stand-ins for the libraries of ST.
- [`bench/`](bench/src/lib.rs) puts a firmware, the port or the C code, together with the circuit and a plate, for the tests and
  for the page in [`web/`](web/).
- [`src/signals.rs`](src/signals.rs) has the groups of signals between the blocks of the control board.

The interfaces of the control board and the front panel have the contacts of the cable by number, so that they can be
connected like the real ones. The commands are in the [README of the repository](../README.md).

## Schematic or code?

**The code was better for**

- several boards that belong together. In the original they are three projects, and that the cable swaps its ends is
  seen only by comparing two drawings. Here the cable is one line of code, and ERC checks it.
- running the firmware with the circuit. The controller, the switch of the heater and the amplifiers of the PT100 are
  tested as one loop, with the circuit that makes the netlist. This works with the C code of the original too.
- asking what happens if. A broken wire, a shorted transistor or a resistor at its limit is a parameter of a test.
  The effect of the tolerances and of the shorted Q2 (see above) was found this way.
- keeping a calculation true. A note in the schematic has an output range of the PT100 amplifier that does not fit its
  resistors. Here a test calculates it from the circuit.

**The schematic was better for**

- following a signal. The power supply is two rows there, from the jack over 5 V to 3.3 V. The drawing made from the code
  has it in many pieces, with the capacitors in a row of their own. The first amplifier of the PT100 (U6) is only a box in it.
- what is not a part on a board. The schematic has the PT100 drawn in its bridge, and the heater as a long wire. In the code
  the sensor is only in the tests, and the heater needs a switch between the wire and a part (`Trace` in
  [`src/heatbed.rs`](src/heatbed.rs)).
- the layout. The original marks the nets that need wide tracks, such as 1 mm for the 24 V, and its project has the
  widths. The code has the marks (`net_class`), but the widths have to be set in a project of KiCad
  ([`differences.md`](differences.md)).

**No difference:** the microcontroller. The original connects its pins by labels and not by wires, so it is a list of pins
and names in both.

Most simulations and the page run the port and not the C code itself. If the original changes, the port has to be changed too,
and the comparison with the C code tells where.

## License

MIT, as the original ([`LICENSE`](LICENSE)). [`NOTICE`](NOTICE) lists the sources, and what is not included.
