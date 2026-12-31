#!/usr/bin/env python3
"""Downloads the firmware of the original with Zephyr (west.yml), and builds it for this computer, with glue/ beside it.

usage: build.py [directory]     default: out/mppt_2420_hc/firmware

Needs git, gcc, and the Python packages of requirements.txt. About 750 MB, only the first time. The program is then
<directory>/build/zephyr/zephyr.exe.
"""

import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
GLUE = HERE / "glue"


def main() -> None:
    default = HERE.parents[1] / "out/mppt_2420_hc/firmware"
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
    run(
        "west", "build", "--pristine=auto", "-b", "native_sim/native/64", "-d", "build", "firmware/app", "--",
        f"-DZEPHYR_EXTRA_MODULES={GLUE}",
        f"-DEXTRA_CONF_FILE={GLUE / 'glue.conf'}",
        f"-DDTC_OVERLAY_FILE={GLUE / 'board.overlay'}",
    )  # fmt: skip
    print(workspace / "build/zephyr/zephyr.exe")


if __name__ == "__main__":
    main()
