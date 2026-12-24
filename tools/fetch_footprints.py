#!/usr/bin/env python3
"""Downloads the footprints that a demo names but does not include, and checks their hashes.

`fetch_footprints.py LIST DIRECTORY` reads a list such as `royalblue54l_feather/footprints.toml` and writes
the libraries, `*.pretty`, to the directory. Do not commit them: the NOTICE of the demo has the reason.
"""

import argparse
import hashlib
import sys
import tomllib
import urllib.parse
import urllib.request
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("list", type=Path)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    config = tomllib.loads(args.list.read_text(encoding="utf-8"))
    for footprint in config["footprints"]:
        path = Path(f"{footprint['library']}.pretty") / f"{footprint['name']}.kicad_mod"
        with urllib.request.urlopen(config["url"] + urllib.parse.quote(str(path)), timeout=60) as response:
            data = response.read()
        found = hashlib.sha256(data).hexdigest()
        if found != footprint["sha256"]:
            sys.exit(f"{path}: the SHA-256 is {found}, not {footprint['sha256']}")
        target = args.directory / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)


if __name__ == "__main__":
    main()
