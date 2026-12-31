# Intended differences

The rewrite has 70 of the 71 parts of the original, all but the logo. They are equal in reference, value, flags,
order number and connections, and in footprint except for the USB connector.

## Logo

LOGO1 is the logo of Lord's Boards on the silkscreen. It has no connection. This is an unofficial
rewrite, so it does not carry the logo.

## Footprint of the USB connector

J3 has a footprint of `marbastlib` in the original. The rewrite uses the one of the same name in KiCad's
library, for the same connector (HRO TYPE-C-31-M-12). The pads of the shield are numbered `SH` there and `S1`
in the original. The comparison takes them for the same pad, so its connection is checked. The pads
have the same positions, sizes and drills as those of J3 on the board of the original; only their shape
differs, with rounded corners in KiCad's library.

## Pin types of the nRF52833

The symbol of the debugger (U5) in Nordic's library leaves the electrical type of nearly all pins unspecified, so
ERC cannot check them. The rewrite gives them types in `src/parts.rs`, by the pin table of the product specification.
This changes neither the symbol file nor a connection, and the comparison does not look at pin types.

# Kept from the original

## The supply contact of the short header

Contact 3 of J2 is on `VSYS`. As we understand the Feather format, this contact is the 5 V of USB there.
`VSYS` is the output of the PMIC that is supplied by USB or by the battery, so an add-on board that expects
5 V does not get it when the board runs from the battery. The symbol in the drawing is `VBUS` with
its value changed to `VSYS`, so this looks like a decision and not a mistake.

## The enable contact

Contact 2 of J2, `ENABLE`, goes to GPIO1 of the PMIC, a general-purpose pin. What it does depends on how the
firmware sets up the PMIC.

## UART shared with the debugger

`UART.RX` and `UART.TX` are on J1 and also on the level shifter of the debugger, which is always enabled. A
device on the header and the debugger can both drive `UART.RX`.

## Outputs of unused regulators

The original ties the output of the unused buck 1 (`VOUT1`) to `VSYS`, which is an output too, and the
outputs of both unused load switches to GND. ERC reports them as conflicting outputs; KiCad does as
well once `pin_to_pin` is turned on, which the original project sets to "ignore". This may be what the
datasheet asks for with unused regulators, but we have not confirmed it. The rewrite keeps the
connections, and `src/pmic.rs` allows the conflict for these pins only.

## Unused channel of the level shifter

Channel 1 of U6 has both sides, `A1` and `B1`, on GND. They are bidirectional pins, for which ERC warns on a net with a
supply output. `src/debugger.rs` allows it for these two pins.

## Parts on the supply made by the debugger

The nRF52833 is supplied at VDDH and makes `nRF52_VDD` with a regulator inside. That net also supplies one side of
the level shifter (U6). An [answer in Nordic's forum](https://devzone.nordicsemi.com/f/nordic-q-a/55545/nrf52833-vdd-external-power)
says that supplying other parts from the VDD pin is not supported on the nRF52833. It is some years old, and we have not
confirmed it in the product specification.

## A resistor across the supply of the debugger

R1 (100 kΩ) is between `nRF52_VDD` and GND, where it only draws a small current. The
output enable of the level shifter (U6) is tied to `nRF52_VDD` directly. R1 may have been meant as the
pull-down of that pin, but this is a guess.

## Test point on one CC line only

TP6 is on `USB.CC2`; `USB.CC1` has none.

## Pull-ups of the external I2C

R2 and R3 (10 kΩ on `I2C.SCL` and `I2C.SDA`) are not mounted. The bus works only if the connected board has
pull-ups, or with those inside the nRF54L15. The I2C of the PMIC has its own, R5 and R7, mounted.

`tests/i2c.rs` simulates both against the rise times of the I2C specification. The 10 kΩ of the PMIC bus are
enough for 400 kHz up to about 35 pF, and for 100 kHz up to about 118 pF. We assume 30 pF for the bus; it was not
measured. On the external bus, 10 kΩ in the connected module would be too weak for 400 kHz with 100 pF, and 2.2 kΩ
would do.

## Pins with two uses

- The user button (SW2) is on `DIG.D11`, which is also on the header. While it is pressed it connects the
  pin to GND, so an output there would be shorted. It has no pull-up on the board.
- The flash is on the SPI of the header. Its chip select has no pull-up, so nothing on the board holds
  it inactive before the firmware drives the pin.

## BOM flags of the test points

TP4 is excluded from the BOM and TP1 to TP3 are not, though all 4 are bare pads marked DNP.

# Not compared

The net class `USB_DIFF`, for D+ and D- of the debugger, is on the same nets as in the original. Its rules for the layout are not in a
netlist: tracks of 0.125 mm with a gap of 0.2032 mm. pcbnew does not take the class from the netlist either, so who lays out the board has
to set both in the project of KiCad. `cargo cuprite check-board` then finds the nets that do not have their class there.
