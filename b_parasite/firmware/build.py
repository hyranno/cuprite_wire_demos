#!/usr/bin/env python3
"""Downloads the firmware of the original with Zephyr (west.yml), and builds it for this computer, with glue/ beside it.

usage: build.py [directory]     default: out/b_parasite/firmware

Needs git, gcc, and the Python packages of requirements.txt. About 650 MB, only the first time. There are two programs, for the two
advertising intervals that the author measured: <directory>/build-30/zephyr/zephyr.exe, the default, and build-100.
"""

import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
GLUE = HERE / "glue"
# The shortest and the longest time between two advertisements, in milliseconds
INTERVALS = [(30, 40), (100, 150)]


def main() -> None:
    default = HERE.parents[1] / "out/b_parasite/firmware"
    workspace = Path(sys.argv[1] if len(sys.argv) > 1 else default).resolve()
    manifest = workspace / "manifest"
    manifest.mkdir(parents=True, exist_ok=True)
    (manifest / "west.yml").write_bytes((HERE / "west.yml").read_bytes())

    def run(*command: str | Path) -> None:
        print("+", *command, flush=True)
        environment = os.environ | {"ZEPHYR_TOOLCHAIN_VARIANT": "host"}
        subprocess.run(command, cwd=workspace, env=environment, check=True)

    if not (workspace / ".west").exists():
        run("west", "init", "-l", manifest)
    run("west", "update", "--narrow", "-o=--depth=1")
    # The point of the demo is that the firmware runs as it is.
    changed = subprocess.check_output(["git", "-C", workspace / "firmware", "status", "--porcelain"], text=True)
    if changed:
        sys.exit(f"the firmware was changed:\n{changed}")
    for shortest, longest in INTERVALS:
        # This Zephyr is the fork of Nordic, which builds more than the firmware without --no-sysbuild.
        run(
            "west", "build", "--no-sysbuild", "--pristine=auto", "-b", "native_sim/native/64", "-d", f"build-{shortest}",
            "firmware/code/samples/ble", "--",
            f"-DZEPHYR_EXTRA_MODULES={workspace / 'firmware/code/prstlib'};{GLUE}",
            f"-DEXTRA_CONF_FILE={GLUE / 'glue.conf'}",
            f"-DDTC_OVERLAY_FILE={GLUE / 'board.overlay'}",
            f"-DCONFIG_PRST_BLE_MIN_ADV_INTERVAL={shortest}",
            f"-DCONFIG_PRST_BLE_MAX_ADV_INTERVAL={longest}",
        )  # fmt: skip
        print(workspace / f"build-{shortest}/zephyr/zephyr.exe")


if __name__ == "__main__":
    main()
