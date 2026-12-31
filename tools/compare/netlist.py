"""Minimal reader for KiCad S-expression netlists (`(export (version "E") ...)`).

From `tools/kicad_netlist.py` of cuprite_wire (MIT, the same author), reduced to what the comparison needs.
"""

import re
from dataclasses import dataclass, field

TOKEN = re.compile(r'\(|\)|"(?:\\.|[^"\\])*"|[^\s()"]+', re.S)
ESCAPES = {"n": "\n", "r": "\r", "t": "\t"}


def _unquote(atom):
    if not atom.startswith('"'):
        return atom
    return re.sub(r"\\(.)", lambda m: ESCAPES.get(m.group(1), m.group(1)), atom[1:-1], flags=re.S)


def parse(text):
    """Parses an S-expression into nested lists of strings."""
    stack = [[]]
    for token in TOKEN.findall(text):
        if token == "(":
            stack.append([])
        elif token == ")":
            done = stack.pop()
            stack[-1].append(done)
        else:
            stack[-1].append(_unquote(token))
    return stack[0][0]


def children(node, name):
    return [child for child in node[1:] if isinstance(child, list) and child and child[0] == name]


def value(node, name):
    found = children(node, name)
    return found[0][1] if found else None


@dataclass
class Component:
    ref: str
    value: str
    footprint: str
    sheet: str
    fields: dict  # name -> text
    flags: frozenset  # of `dnp`, `exclude_from_bom`, `exclude_from_board`


@dataclass
class Netlist:
    components: dict = field(default_factory=dict)  # ref -> Component
    nets: dict = field(default_factory=dict)  # name -> {(ref, pad)}
    classes: dict = field(default_factory=dict)  # name of a net -> its net classes, but for `Default`


FLAGS = {"dnp", "exclude_from_bom", "exclude_from_board"}


def read(text):
    root = parse(text)
    netlist = Netlist()
    for comp in children(children(root, "components")[0], "comp"):
        ref = value(comp, "ref")
        fields = children(comp, "fields")
        properties = {value(p, "name") for p in children(comp, "property")}
        netlist.components[ref] = Component(
            ref=ref,
            value=value(comp, "value"),
            footprint=value(comp, "footprint") or "",
            sheet=value(children(comp, "sheetpath")[0], "names"),
            fields={value(f, "name"): (f[2] if len(f) > 2 else "")
                    for f in (children(fields[0], "field") if fields else [])},
            flags=frozenset(properties & FLAGS),
        )
    for net in children(children(root, "nets")[0], "net"):
        name = value(net, "name")
        netlist.nets[name] = {(value(node, "ref"), value(node, "pin")) for node in children(net, "node")}
        netlist.classes[name] = frozenset((value(net, "class") or "").split(",")) - {"", "Default"}
    return netlist
