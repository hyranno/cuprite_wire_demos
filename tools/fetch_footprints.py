#!/usr/bin/env python3
"""Downloads the footprints that a demo names but does not include, and checks their hashes.

`fetch_footprints.py LIST DIRECTORY` reads a list such as `royalblue54l_feather/footprints.toml` and writes
the libraries, `*.pretty`, to the directory. Do not commit them: the NOTICE of the demo has the reason.

`cargo cuprite check-footprints` takes each library from one directory only. So the libraries of the demo itself, in the
directory that `include` of the list names, are copied to the same place, and where the list has a footprint for a library of
KiCad, the others of that library too.
"""

import argparse
import hashlib
import os
import shutil
import sys
import time
import tomllib
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path


# Seconds to wait before each further attempt.
RETRY_DELAYS = [2, 5, 15]


def download(url):
    """The content of the URL. Tries again after errors that may pass, such as HTTP 503."""
    for delay in [*RETRY_DELAYS, None]:
        try:
            with urllib.request.urlopen(url, timeout=60) as response:
                return response.read()
        except OSError as error:  # URLError, HTTPError and timeouts
            permanent = isinstance(error, urllib.error.HTTPError) and error.code < 500 and error.code != 429
            if permanent or delay is None:
                sys.exit(f"{url}: {error}")
            print(f"{url}: {error}; trying again in {delay} s", file=sys.stderr)
            time.sleep(delay)


def copy_missing(source, target):
    """Copies the footprints of a library that the target has not."""
    target.mkdir(parents=True, exist_ok=True)
    for file in source.glob("*.kicad_mod"):
        if not (target / file.name).exists():
            shutil.copyfile(file, target / file.name)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("list", type=Path)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    config = tomllib.loads(args.list.read_text(encoding="utf-8"))
    for footprint in config["footprints"]:
        path = Path(f"{footprint['library']}.pretty") / f"{footprint['name']}.kicad_mod"
        # `path` is where the file is below the URL, if the directory there is not named after the library.
        # A footprint may have a `url` of its own, if it is from another place than the others.
        url = footprint.get("url", config["url"])
        data = download(url + urllib.parse.quote(footprint.get("path", str(path))))
        found = hashlib.sha256(data).hexdigest()
        if found != footprint["sha256"]:
            sys.exit(f"{path}: the SHA-256 is {found}, not {footprint['sha256']}")
        target = args.directory / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
    if "include" in config:
        for library in (args.list.parent / config["include"]).glob("*.pretty"):
            copy_missing(library, args.directory / library.name)
    kicad = Path(os.environ.get("KICAD10_FOOTPRINT_DIR", "/usr/share/kicad/footprints"))
    for library in {f"{footprint['library']}.pretty" for footprint in config["footprints"]}:
        if (kicad / library).is_dir():
            copy_missing(kicad / library, args.directory / library)


if __name__ == "__main__":
    main()
