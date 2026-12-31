#!/usr/bin/env python3
"""Compares a netlist with the board of the original: parts, values, footprints, and which pads are connected.

For an original whose schematic had to be converted to a newer format of KiCad: its board, which was not converted, tells
whether the conversion changed the circuit. `compare_board.py CONFIG NETLIST` downloads the board. CONFIG is a TOML file:

    url = "https://..."       # the .kicad_pcb file
    sha256 = "..."
    differences = [           # those of the original itself, as printed by this tool
        "C1: value 560µF -> 390µF",
    ]

The names of the nets are not compared. A listed difference that does not occur is an error too.
"""

import argparse
import hashlib
import sys
import tomllib
from pathlib import Path

import netlist as kicad

sys.path.append(str(Path(__file__).resolve().parent.parent))
from fetch_footprints import download  # noqa: E402


def read_board(text):
    """{reference: (value, footprint)} and {(reference, pad): net or None} of a board of KiCad 5."""
    root = kicad.parse(text)
    parts, pads = {}, {}
    for module in kicad.children(root, "module"):
        texts = {t[1]: t[2] for t in kicad.children(module, "fp_text")}
        ref = texts["reference"]
        if ref in parts:
            raise ValueError(f"two footprints are {ref}")
        parts[ref] = (texts["value"], module[1])
        for pad in kicad.children(module, "pad"):
            if pad[1] in ("", "~"):
                continue
            net = kicad.children(pad, "net")
            name = net[0][2] if net else None
            if pads.setdefault((ref, pad[1]), name) != name:
                raise ValueError(f"the pads {ref}.{pad[1]} are on several nets")
    if not parts:
        raise ValueError("no footprints: is this a board of KiCad 5?")
    return parts, pads


def groups(pads):
    """The sets of connected pads. A pad without a net is alone."""
    nets = {}
    for pad, net in pads.items():
        nets.setdefault(pad if net is None else net, set()).add(pad)
    return {frozenset(nodes) for nodes in nets.values()}


def compare(netlist, parts, pads):
    found = [f"{ref}: not on the board" for ref in netlist.components.keys() - parts.keys()]
    found += [f"{ref}: only on the board" for ref in parts.keys() - netlist.components.keys()]
    for ref in netlist.components.keys() & parts.keys():
        part = netlist.components[ref]
        for what, a, b in zip(("value", "footprint"), (part.value, part.footprint), parts[ref]):
            if a != b:
                found.append(f"{ref}: {what} {a} -> {b}")
    ours = {pad: name for name, nodes in netlist.nets.items() for pad in nodes}
    found += [f"{'.'.join(pad)}: not on the board" for pad in ours.keys() - pads.keys()]
    # A pad without a net may have no pin, such as that of a mounting hole.
    found += [f"{'.'.join(pad)}: only on the board" for pad in pads.keys() - ours.keys() if pads[pad] is not None]
    common = ours.keys() & pads.keys()
    a, b = (groups({pad: nets[pad] for pad in common}) for nets in (ours, pads))
    for where, nodes in [("schematic", n) for n in a - b] + [("board", n) for n in b - a]:
        found.append(f"connected only in the {where}: " + ", ".join(".".join(pad) for pad in sorted(nodes)))
    return sorted(found)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("config", type=Path)
    parser.add_argument("netlist", type=Path)
    args = parser.parse_args()
    config = tomllib.loads(args.config.read_text(encoding="utf-8"))
    data = download(config["url"])
    if (found := hashlib.sha256(data).hexdigest()) != config["sha256"]:
        sys.exit(f"{config['url']}: the SHA-256 is {found}, not {config['sha256']}")
    netlist = kicad.read(args.netlist.read_text(encoding="utf-8"))
    found = compare(netlist, *read_board(data.decode("utf-8")))
    known = config.get("differences", [])
    problems = [d for d in found if d not in known]
    problems += [f"listed difference that does not occur: {d}" for d in known if d not in found]
    if problems:
        sys.exit("\n".join(problems))
    print(f"equal to the board: {len(netlist.components)} parts, {len(known)} known differences")


if __name__ == "__main__":
    main()
