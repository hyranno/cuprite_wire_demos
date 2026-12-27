# Intended differences

The rewrite has all 63 parts of the original. They are equal in reference, value, footprint, flags, order numbers
and connections, except for the numbers of the pads below. No difference changes the circuit.

## Direction of R206

The two channels of the original are the same circuit, but R206 is turned around: its pad 1 is at the feedback
network, while pad 1 of R106 is at the output of the op-amp. It makes no difference to a resistor. The rewrite has
one description for both channels, so R206 has the direction of R106. This was the only difference between the channels.

## Pad numbers of the relay

KiCad's library has changed the footprint of the relay (K1), `Relay_DPDT_Omron_G6K-2F-Y`, without a change of its
name. The pads were numbered 1 to 8, as in the original. In the library of KiCad 10.0.8 they are
`A1`, `A2` (coil), `11`, `12`, `14` and `21`, `22`, `24` (contacts), and the symbol `Relay:G6K-2` is replaced by
`Relay:Omron_G6K-2` with these numbers. The rewrite uses the libraries as they are now.

| Original | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| Rewrite | A1 | 12 | 11 | 14 | 24 | 21 | 22 | A2 |

The pads of the footprint on the board of the original and in the library have the same positions, which gives this table. The comparison
uses it, so the connections of the relay are checked.

The original works with the copies of the symbol and the footprint inside its files. Updating only the footprint from
the library would leave K1 without connections there: update both, or neither.

# Kept from the original

## The name of the supply

The net `24VDC+` has about 20.8 V: 1.25 V · (1 + R19 / R20) with 4.7 kΩ and 300 Ω. Prototype v2 made 24.6 V, and the name
has stayed.

## The note about the reference

A text in the schematic says that the reference of half the supply is filtered with 10 µF. C34 and C35 are 22 µF; the
design notes of the original explain that about 10 µF of it are left at this voltage.

## The date of the drawing

The title block has the date `2026-27-01`, which is no date. It does not matter to the circuit.

# Not compared

C103 and C203 are electrolytic, but drawn with the symbol of an unpolarized capacitor. The rewrite uses the polarized one. The
positive pad is at R104 and R204 in both, which is right: the DC voltage there is about 10 V.
