#!/usr/bin/env python3
"""Exports the netlist of a KiCad schematic without the parts that differ between machines and runs.

`export_original.py SCHEMATIC NETLIST` writes the file, and `--check` compares it with the committed
one instead. Only `components` and `nets` are kept: `design` has the date and the path of the
schematic, and `libparts` has excerpts of the symbol libraries, which are not needed.
"""

import argparse
import os
import subprocess
import sys
import tempfile
from pathlib import Path


def sections(text):
    """The top-level sections of the netlist, as {name: text}."""
    found, depth, start, quoted, escaped = {}, 0, None, False, False
    for i, char in enumerate(text):
        if quoted:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == '"':
                quoted = False
        elif char == '"':
            quoted = True
        elif char == "(":
            depth += 1
            if depth == 2:
                start = i
        elif char == ")":
            if depth == 2:
                section = text[start:i + 1]
                found[section[1:].split(None, 1)[0]] = section
            depth -= 1
    return found


def export(schematic):
    with tempfile.TemporaryDirectory() as home:
        env = {**os.environ, "XDG_CONFIG_HOME": f"{home}/config", "XDG_CACHE_HOME": f"{home}/cache",
               "XDG_DATA_HOME": f"{home}/data"}
        out = Path(home) / "out.net"
        subprocess.run(["kicad-cli", "sch", "export", "netlist", "-o", out, schematic], env=env,
                       check=True, stdout=subprocess.DEVNULL)
        kept = sections(out.read_text(encoding="utf-8"))
    return f'(export (version "E")\n  {kept["components"]}\n  {kept["nets"]})\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("schematic", type=Path)
    parser.add_argument("netlist", type=Path)
    parser.add_argument("--check", action="store_true", help="compare with the file instead of writing it")
    args = parser.parse_args()
    text = export(args.schematic)
    if not args.check:
        args.netlist.write_text(text, encoding="utf-8")
    elif args.netlist.read_text(encoding="utf-8") != text:
        sys.exit(f"{args.netlist} is not what kicad-cli exports from {args.schematic}")


if __name__ == "__main__":
    main()
