#!/usr/bin/env python3
"""Downloads the footprints that a demo names but does not include, and checks their hashes.

`fetch_footprints.py LIST DIRECTORY` reads a list such as `royalblue54l_feather/footprints.toml` and writes
the libraries, `*.pretty`, to the directory. Do not commit them: the NOTICE of the demo has the reason.
"""

import argparse
import hashlib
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


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("list", type=Path)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    config = tomllib.loads(args.list.read_text(encoding="utf-8"))
    for footprint in config["footprints"]:
        path = Path(f"{footprint['library']}.pretty") / f"{footprint['name']}.kicad_mod"
        # `path` is where the file is below the URL, if the directory there is not named after the library.
        data = download(config["url"] + urllib.parse.quote(footprint.get("path", str(path))))
        found = hashlib.sha256(data).hexdigest()
        if found != footprint["sha256"]:
            sys.exit(f"{path}: the SHA-256 is {found}, not {footprint['sha256']}")
        target = args.directory / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)


if __name__ == "__main__":
    main()
