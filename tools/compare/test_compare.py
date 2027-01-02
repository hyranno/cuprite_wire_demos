"""Tests that the comparison fails when it should: `python3 -m unittest discover tools/compare`.

They change the netlist of the original in one place and compare it with the unchanged one.
"""

import copy
import unittest
from decimal import Decimal
from pathlib import Path

import netlist as kicad
from compare import check_allowed, compare, normal_value, snapshot_refs

ORIGINAL = Path(__file__).resolve().parents[2] / "royalblue54l_feather" / "original.net"


class Compare(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.original = kicad.read(ORIGINAL.read_text(encoding="utf-8"))

    def setUp(self):
        self.ours = copy.deepcopy(self.original)
        self.config = {"refs": {f"/{ref}": ref for ref in self.original.components}, "fields": ["LCSC"]}

    def compare(self, sheets=None):
        paths = {f"/{ref}": ref for ref in self.ours.components
                 if sheets is None or self.original.components[ref].sheet in sheets}
        return compare(self.original, self.ours, paths, self.config, sheets)

    def move(self, pin, to):
        """Moves a pad to the net of another pad."""
        for nodes in self.ours.nets.values():
            nodes.discard(pin)
        next(nodes for nodes in self.ours.nets.values() if to in nodes).add(pin)

    def test_equal(self):
        self.assertEqual(self.compare(), [])

    def test_net_names_do_not_matter(self):
        new_names = {name: f"x{i}" for i, name in enumerate(self.ours.nets)}
        self.ours.nets = {new_names[name]: nodes for name, nodes in self.ours.nets.items()}
        self.ours.classes = {new_names[name]: classes for name, classes in self.ours.classes.items()}
        self.assertEqual(self.compare(), [])

    def test_net_classes(self):
        self.ours.classes["/Debugger/D+"] = frozenset()
        self.ours.classes["GND"] = frozenset({"WIDE", "GROUND"})
        self.assertEqual(self.compare(), [
            "net /Debugger/D+: class USB_DIFF -> (none)",
            "net GND: class (none) -> GROUND, WIDE",
        ])

    def test_moved_wire(self):
        self.move(("R4", "2"), ("U2", "20"))  # GND -> VSYS
        found = self.compare()
        self.assertTrue(any("net GND is split" in d and "| R4.2" in d for d in found), found)
        self.assertTrue(any("GND, VSYS are joined" in d for d in found), found)

    def rename_shield(self):
        next(n for n in self.ours.nets.values() if ("J3", "S1") in n).symmetric_difference_update(
            {("J3", "S1"), ("J3", "SH")})

    def test_swapped_pads(self):
        for nodes in self.ours.nets.values():
            for pad in [pad for pad in [("R4", "1"), ("R4", "2")] if pad in nodes]:
                nodes.remove(pad)
                nodes.add(("R4", "2" if pad[1] == "1" else "1", "moved"))
        self.ours.nets = {name: {pad[:2] for pad in nodes} for name, nodes in self.ours.nets.items()}
        self.assertTrue(any("is split" in d for d in self.compare()))
        one = {"original": "R4.1", "rewrite": "R4.2", "reason": "x"}
        other = {"original": "R4.2", "rewrite": "R4.1", "reason": "x"}
        self.config["pads"] = [one, other]
        self.assertEqual(self.compare(), [])
        self.config["pads"] = [one]
        self.assertIn("R4.1 -> R4.2: in [[pads]] but not a renamed pad", self.compare())

    def test_renamed_pad(self):
        self.rename_shield()
        self.assertEqual(self.compare(), ["J3.S1: pad only in the original", "J3.SH: pad only in the rewrite"])
        self.config["pads"] = [{"original": "J3.S1", "rewrite": "J3.SH", "reason": "x"}]
        self.assertEqual(self.compare(), [])
        self.move(("J3", "SH"), ("J3", "A4"))  # GND -> USB.VBUS
        self.assertTrue(any("is split" in d and "| J3.S1" in d for d in self.compare()), self.compare())

    def test_stale_pad(self):
        self.config["pads"] = [{"original": "J3.S1", "rewrite": "J3.SH", "reason": "x"}]
        self.assertEqual(self.compare(), ["J3.S1 -> J3.SH: in [[pads]] but not a renamed pad"])
        self.assertEqual(check_allowed([], self.config, set()), ["no heading `x` for the pad J3.S1"])

    def test_footprint_of_another_library(self):
        old = self.original.components["R4"].footprint
        same = [part for part in self.ours.components.values() if part.footprint == old]
        self.assertGreater(len(same), 1)
        for part in same:
            part.footprint = "Other:R"
        self.assertEqual(len(self.compare()), len(same))
        self.config["footprints"] = [{"original": old, "rewrite": "Other:R", "reason": "x"}]
        self.assertEqual(self.compare(), [])
        self.assertEqual(check_allowed([], self.config, set()), [f"no heading `x` for the footprint {old}"])
        # It is for all parts with this footprint, not for any of them.
        self.ours.components["R4"].footprint = old
        self.assertEqual(self.compare(), [f"R4: footprint {old} -> {old}"])

    def test_stale_footprint(self):
        self.config["footprints"] = [{"original": "A:R", "rewrite": "B:R", "reason": "x"}]
        self.assertEqual(self.compare(), ["A:R -> B:R: in [[footprints]] but no part has it"])

    def test_swapped_wires(self):
        # Two nets with equally many pads, which a comparison of the sizes would miss.
        for nodes in self.ours.nets.values():
            if ("D3", "2") in nodes:
                red = nodes
            if ("D3", "3") in nodes:
                green = nodes
        red ^= {("D3", "2"), ("D3", "3")}
        green ^= {("D3", "2"), ("D3", "3")}
        self.assertEqual(len(self.compare()), 4)

    def test_joined_nets(self):
        vdd = next(name for name, nodes in self.ours.nets.items() if ("JP1", "2") in nodes)
        self.ours.nets["VSYS"] |= self.ours.nets.pop(vdd)
        self.assertEqual(len(self.compare()), 1)

    def test_missing_part(self):
        del self.ours.components["R4"]
        self.ours.nets = {n: {p for p in nodes if p[0] != "R4"} for n, nodes in self.ours.nets.items()}
        self.assertEqual(self.compare(), ["/R4: in [refs] but not in the circuit", "R4: missing"])

    def test_missing_pad(self):
        self.ours.nets["GND"].discard(("U2", "33"))
        self.assertEqual(self.compare(), ["U2.33: pad only in the original"])

    def test_part_without_reference(self):
        del self.config["refs"]["/R4"]
        self.assertEqual(self.compare(), ["/R4: not in [refs]", "R4: missing"])

    def test_other_reference(self):
        paths = {f"/{ref}": ref for ref in self.ours.components} | {"/R4": "R99"}
        self.ours.components["R99"] = self.ours.components.pop("R4")
        self.ours.nets = {name: {("R99" if ref == "R4" else ref, pad) for ref, pad in nodes}
                          for name, nodes in self.ours.nets.items()}
        found = compare(self.original, self.ours, paths, self.config)
        self.assertEqual(found, ["R4: reference R4 -> R99"])

    def test_reference_twice(self):
        self.config["refs"]["/C2"] = "C3"
        with self.assertRaises(ValueError):
            self.compare()

    def test_properties(self):
        part = self.ours.components["R4"]
        part.value, part.footprint = "33k", "Resistor_SMD:R_0603_1608Metric"
        part.flags, part.fields = frozenset({"dnp"}), {}
        self.assertEqual(self.compare(), [
            "R4: dnp added",
            "R4: field LCSC C25778 -> (none)",
            "R4: footprint Resistor_SMD:R_0402_1005Metric -> Resistor_SMD:R_0603_1608Metric",
            "R4: value 330kR -> 33k",
        ])

    def test_one_sheet(self):
        self.ours.components = {r: c for r, c in self.ours.components.items() if c.sheet == "/nPM1300/"}
        self.config["refs"] = {f"/{ref}": ref for ref in self.ours.components}
        self.ours.nets = {n: {p for p in nodes if p[0] in self.ours.components}
                          for n, nodes in self.ours.nets.items()}
        self.assertEqual(self.compare({"/nPM1300/"}), [])
        self.move(("D3", "1"), ("C1", "1"))  # VSYS -> VDD
        self.assertNotEqual(self.compare({"/nPM1300/"}), [])

    def test_allowed(self):
        config = {"allow": [{"difference": "a", "reason": "known"}]}
        self.assertEqual(check_allowed(["a"], config, {"known"}), [])
        self.assertEqual(check_allowed(["a", "b"], config, {"known"}), ["b"])
        self.assertEqual(len(check_allowed([], config, {"known"})), 1)  # stale
        self.assertEqual(len(check_allowed(["a"], config, set())), 1)  # not explained


class Text(unittest.TestCase):
    def test_values(self):
        self.assertEqual(normal_value("100kR"), normal_value("100k"))
        self.assertEqual(normal_value("2.2uF"), normal_value("2.2u"))
        self.assertEqual(normal_value("0.1uF"), normal_value("100n"))
        self.assertEqual(normal_value("10R"), Decimal(10))
        self.assertNotEqual(normal_value("1M"), normal_value("1m"))
        self.assertEqual(normal_value("nPM1300-QEXX"), "nPM1300-QEXX")

    def test_snapshot(self):
        self.assertEqual(snapshot_refs("# x\n\ncomponent /a/b R1\n  value 1\n\nnet /N\n  /a/b 1\n"),
                         {"/a/b": "R1"})


if __name__ == "__main__":
    unittest.main()
