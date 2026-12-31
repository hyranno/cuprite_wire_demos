"""Tests of compare_board.py: `python3 -m unittest discover tools/compare`."""

import unittest

import compare_board
import netlist as kicad

BOARD = """(kicad_pcb (version 20171130)
  (module Lib:R (layer Top) (fp_text reference R1 (at 0 0)) (fp_text value 1k (at 0 0))
    (pad 1 smd rect (net 1 A)) (pad 2 smd rect (net 2 GND)) (pad "" smd rect))
  (module Lib:U (layer Top) (fp_text reference U1 (at 0 0)) (fp_text value X (at 0 0))
    (pad 1 smd rect (net 1 A)) (pad 2 smd rect (net 2 GND)) (pad 2 smd rect (net 2 GND)) (pad 3 smd rect)))"""


def part(ref, value, footprint):
    return kicad.Component(ref, value, footprint, "/", {}, frozenset())


class CompareBoard(unittest.TestCase):
    def setUp(self):
        self.netlist = kicad.Netlist(
            components={"R1": part("R1", "1k", "Lib:R"), "U1": part("U1", "X", "Lib:U")},
            nets={"/A": {("R1", "1"), ("U1", "1")}, "GND": {("R1", "2"), ("U1", "2")},
                  "unconnected": {("U1", "3")}},
        )

    def found(self, board=BOARD):
        return compare_board.compare(self.netlist, *compare_board.read_board(board))

    def test_equal(self):
        self.assertEqual(self.found(), [])

    def test_value_and_footprint(self):
        self.netlist.components["R1"] = part("R1", "2k", "Lib:C")
        self.assertEqual(self.found(), ["R1: footprint Lib:C -> Lib:R", "R1: value 2k -> 1k"])

    def test_missing_parts(self):
        del self.netlist.components["R1"]
        self.netlist.components["R2"] = part("R2", "1k", "Lib:R")
        self.assertEqual(self.found(), ["R1: only on the board", "R2: not on the board"])

    def test_cut_wire(self):
        self.netlist.nets["/A"].remove(("U1", "1"))
        self.netlist.nets["cut"] = {("U1", "1")}
        self.assertEqual(self.found(), [
            "connected only in the board: R1.1, U1.1",
            "connected only in the schematic: R1.1",
            "connected only in the schematic: U1.1",
        ])

    def test_missing_pin(self):
        self.netlist.nets["/A"].remove(("U1", "1"))
        self.assertEqual(self.found(), ["U1.1: only on the board"])

    def test_pad_without_pin_and_net(self):
        del self.netlist.nets["unconnected"]
        self.assertEqual(self.found(), [])

    def test_pads_of_one_number_on_two_nets(self):
        with self.assertRaises(ValueError):
            self.found(BOARD.replace("(pad 2 smd rect (net 2 GND)) (pad 3", "(pad 2 smd rect (net 1 A)) (pad 3"))

    def test_other_format(self):
        with self.assertRaises(ValueError):
            self.found("(kicad_pcb (version 20240108))")


if __name__ == "__main__":
    unittest.main()
