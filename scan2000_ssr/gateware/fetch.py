#!/usr/bin/env python3
"""Downloads the files of `sources.toml`, which are not in this repository, and checks their hashes.

It writes to `out/scan2000_ssr/`, where the tests look for them. Do not commit them, nor publish what is built from the gateware without
its source: it is under the GPL-3.0.
"""

import hashlib
import sys
import tomllib
from pathlib import Path

DIRECTORY = Path(__file__).resolve().parent
REPOSITORY = DIRECTORY.parent.parent
sys.path.insert(0, str(REPOSITORY / "tools"))

from fetch_footprints import download  # noqa: E402


def main():
    config = tomllib.loads((DIRECTORY / "sources.toml").read_text(encoding="utf-8"))
    for source in config["sources"]:
        for name, expected in source["files"].items():
            target = REPOSITORY / "out/scan2000_ssr" / source["directory"] / name
            if target.exists() and hashlib.sha256(target.read_bytes()).hexdigest() == expected:
                continue
            data = download(source["url"] + name)
            found = hashlib.sha256(data).hexdigest()
            if found != expected:
                sys.exit(f"{name}: the SHA-256 is {found}, not {expected}")
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)


if __name__ == "__main__":
    main()
