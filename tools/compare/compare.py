#!/usr/bin/env python3
"""Compares the netlist of a rewritten circuit with that of the original KiCad schematic.

Checked: the parts, their references, values, footprints, flags (DNP, BOM) and chosen fields,
which pads are connected, and the net classes. Net names and the symbols are not compared. The correspondence
of the parts and the intended differences are in a TOML file:

    fields = ["LCSC"]                  # fields that must be equal
    differences = "differences.md"     # explains each `reason` below

    [refs]                             # instance path in the code = reference in the original
    "/pmic/pmic" = "U2"

    [[allow]]                          # an intended difference, as printed by this tool
    difference = "U2: value ..."
    reason = "heading-in-differences-md"

    [[pads]]                           # a pad with another number in the footprint of the rewrite;
    original = "J3.S1"                 # its connections are compared all the same
    rewrite = "J3.SH"
    reason = "heading-in-differences-md"

    [[footprints]]                     # the same footprint in another library, for all parts that have it
    original = "MyLib:R_1206_3216Metric"
    rewrite = "Resistor_SMD:R_1206_3216Metric"
    reason = "heading-in-differences-md"

Two entries of `pads` swap the pads of a part that is turned around in the rewrite.

An allowed difference that does not occur, or whose reason is not a heading of the document, is an
error too, so the list cannot become stale.
"""

import argparse
import re
import sys
import tomllib
from decimal import Decimal, InvalidOperation
from pathlib import Path

import netlist as kicad

PREFIXES = {"p": -12, "n": -9, "u": -6, "µ": -6, "μ": -6, "m": -3, "": 0, "k": 3, "K": 3, "M": 6, "G": 9}
VALUE = re.compile(r"([0-9]+(?:\.[0-9]+)?)\s*([pnuµμmkKMG]?)(R|Ω|Ω|F|H)?")


def normal_value(text):
    """A number for a value like `100kR`, `2.2uF` or `100k`; other text as it is.

    The unit is kept out: a resistor and a capacitor are told apart by their footprints.
    """
    match = VALUE.fullmatch(text.strip())
    if not match:
        return text
    try:
        return Decimal(match[1]).scaleb(PREFIXES[match[2]]).normalize()
    except InvalidOperation:
        return text


def snapshot_refs(text):
    """{instance path: reference} of a cuprite_wire netlist snapshot."""
    return dict(re.findall(r"^component (\S+) (\S+)$", text, re.M))


def pins(nodes):
    return ", ".join(".".join(pin) for pin in sorted(nodes))


def compare(original, ours, paths, config, sheets=None):
    """The differences, one line each, with the references of the original.

    `paths` is {instance path: reference in ours}. With `sheets`, only the parts on these sheets of the
    original are compared, and of each net only the pads of these parts.
    """
    found = []
    expected = {ref: part for ref, part in original.components.items()
                if sheets is None or part.sheet in sheets}
    refs = config.get("refs", {})
    if doubled := {ref for ref in refs.values() if list(refs.values()).count(ref) > 1}:
        raise ValueError(f"[refs] has a reference twice: {', '.join(sorted(doubled))}")
    if set(paths.values()) != set(ours.components):
        raise ValueError("the snapshot and the netlist have different parts: write both again")

    # The parts.
    ref_of = {}
    for path, own_ref in paths.items():
        if path not in refs:
            found.append(f"{path}: not in [refs]")
        elif refs[path] not in expected:
            found.append(f"{path}: the original has no {refs[path]} here")
        else:
            ref_of[own_ref] = refs[path]
    found += [f"{path}: in [refs] but not in the circuit" for path in refs if path not in paths]
    found += [f"{ref}: missing" for ref in expected if ref not in ref_of.values()]

    # Their properties.
    moved = {entry["original"]: entry["rewrite"] for entry in config.get("footprints", [])}
    used = {expected[ref].footprint for own_ref, ref in ref_of.items()
            if moved.get(expected[ref].footprint) == ours.components[own_ref].footprint}
    found += [f"{old} -> {new}: in [[footprints]] but no part has it" for old, new in moved.items()
              if old not in used or old == new]
    for own_ref, ref in ref_of.items():
        a, b = expected[ref], ours.components[own_ref]
        if own_ref != ref:
            found.append(f"{ref}: reference {ref} -> {own_ref}")
        if normal_value(a.value) != normal_value(b.value):
            found.append(f"{ref}: value {a.value} -> {b.value}")
        if moved.get(a.footprint, a.footprint) != b.footprint:
            found.append(f"{ref}: footprint {a.footprint} -> {b.footprint}")
        for flag in sorted(a.flags ^ b.flags):
            found.append(f"{ref}: {flag} {'removed' if flag in a.flags else 'added'}")
        for name in config.get("fields", []):
            old, new = a.fields.get(name, ""), b.fields.get(name, "")
            if old != new:
                found.append(f"{ref}: field {name} {old or '(none)'} -> {new or '(none)'}")

    # Pads with another number, by the number in the rewrite.
    renamed = {tuple(pad["rewrite"].split(".")): tuple(pad["original"].split("."))
               for pad in config.get("pads", [])}
    old_pads = set().union(*original.nets.values())
    new_pads = {(ref_of[r], pad) for nodes in ours.nets.values() for r, pad in nodes if r in ref_of}
    for new, old in renamed.items():
        # A number may be in both only if the list renames that pad too, as when two pads are swapped.
        stale = (new in old_pads and new not in renamed.values()) or (old in new_pads and old not in renamed)
        if new not in new_pads or old not in old_pads or stale or new == old:
            found.append(f"{'.'.join(old)} -> {'.'.join(new)}: in [[pads]] but not a renamed pad")

    # The nets, as sets of pads. Parts without a counterpart are reported above and left out here.
    common = set(ref_of.values())
    old_nets = {name: {p for p in nodes if p[0] in common} for name, nodes in original.nets.items()}
    new_nets = {name: {renamed.get((ref_of[r], pad), (ref_of[r], pad)) for r, pad in nodes if r in ref_of}
                for name, nodes in ours.nets.items()}
    old_of = {pin: name for name, nodes in old_nets.items() for pin in nodes}
    new_of = {pin: name for name, nodes in new_nets.items() for pin in nodes}
    found += [f"{'.'.join(pin)}: pad only in the original" for pin in old_of.keys() - new_of.keys()]
    found += [f"{'.'.join(pin)}: pad only in the rewrite" for pin in new_of.keys() - old_of.keys()]
    both = old_of.keys() & new_of.keys()
    for name, nodes in old_nets.items():
        parts = {}
        for pin in nodes & both:
            parts.setdefault(new_of[pin], set()).add(pin)
        if len(parts) > 1:
            found.append(f"net {name} is split: " + " | ".join(sorted(map(pins, parts.values()))))
    for name, nodes in new_nets.items():
        parts = {}
        for pin in nodes & both:
            parts.setdefault(old_of[pin], set()).add(pin)
        if len(parts) > 1:
            found.append(f"nets {', '.join(sorted(parts))} are joined: "
                         + " | ".join(sorted(map(pins, parts.values()))))

    # The net classes, of the nets that have pads in common.
    for old, new in {(old_of[pin], new_of[pin]) for pin in both}:
        a, b = (", ".join(sorted(classes)) or "(none)" for classes in (original.classes[old], ours.classes[new]))
        if a != b:
            found.append(f"net {old}: class {a} -> {b}")
    return sorted(found)


def check_allowed(found, config, headings):
    """The differences that are not allowed, and what is wrong with the list of allowed ones."""
    allowed = {}
    problems = []
    for entry in config.get("pads", []):
        if entry["reason"] not in headings:
            problems.append(f"no heading `{entry['reason']}` for the pad {entry['original']}")
    for entry in config.get("footprints", []):
        if entry["reason"] not in headings:
            problems.append(f"no heading `{entry['reason']}` for the footprint {entry['original']}")
    for entry in config.get("allow", []):
        allowed[entry["difference"]] = entry["reason"]
        if entry["reason"] not in headings:
            problems.append(f"no heading `{entry['reason']}` for the allowed difference: {entry['difference']}")
        if entry["difference"] not in found:
            problems.append(f"allowed difference that does not occur: {entry['difference']}")
    return [d for d in found if d not in allowed] + problems


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("config", type=Path, help="the TOML file")
    parser.add_argument("original", type=Path, help="netlist of the original (export_original.py)")
    parser.add_argument("directory", type=Path, help="has board.net and board.snapshot of the rewrite")
    parser.add_argument("--sheet", action="append", help="compare only this sheet, e.g. /nPM1300/")
    args = parser.parse_args()
    config = tomllib.loads(args.config.read_text(encoding="utf-8"))
    original = kicad.read(args.original.read_text(encoding="utf-8"))
    ours = kicad.read((args.directory / "board.net").read_text(encoding="utf-8"))
    paths = snapshot_refs((args.directory / "board.snapshot").read_text(encoding="utf-8"))
    if unknown := set(args.sheet or []) - {part.sheet for part in original.components.values()}:
        sys.exit(f"the original has no sheet {', '.join(sorted(unknown))}")
    headings = set()
    if document := config.get("differences"):
        text = (args.config.parent / document).read_text(encoding="utf-8")
        headings = set(re.findall(r"^#+ (.+?)\s*$", text, re.M))
    found = compare(original, ours, paths, config, args.sheet and set(args.sheet))
    problems = check_allowed(found, config, headings)
    for problem in problems:
        print(problem)
    if problems:
        sys.exit(1)
    intended = sum(len(config.get(kind, [])) for kind in ("allow", "pads", "footprints"))
    print(f"equal: {len(ours.components)} parts, {intended} intended differences")


if __name__ == "__main__":
    main()
