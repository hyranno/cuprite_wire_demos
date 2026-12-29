#!/usr/bin/env python3
"""Builds the page of the hot plate for a browser, `reflow_hot_plate/web/`, into a directory to serve.

Needs Emscripten, Rust's target `wasm32-unknown-emscripten` and the source of ngspice, as in the devcontainer. The first run
builds ngspice for WebAssembly into `target/ngspice-wasm/`, which takes about a minute.
"""

import argparse
import hashlib
import json
import os
import shutil
import subprocess
from pathlib import Path

from fetch_footprints import download

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "target"
PAGE = ROOT / "reflow_hot_plate/web"
PROGRAM = "reflow_hot_plate_web"
TRIPLE = "wasm32-unknown-emscripten"

# The script is not part of a published crate.
NGSPICE_SCRIPT = "https://raw.githubusercontent.com/hyranno/cuprite_wire/v0.11.0/tools/build_ngspice_wasm.sh"
NGSPICE_SCRIPT_SHA256 = "8bf5c606f4611cdf912e67a1f282a0867bbd3e57f072422faccdd9c2f85ad5a5"


def run(command, **options):
    return subprocess.run(command, check=True, cwd=ROOT, **options)


def emscripten_environment():
    """The environment for Emscripten, with a copy of its cache if the installed one is read-only."""
    environment = dict(os.environ)
    if "EM_CACHE" not in environment:
        cache = Path(run(["em-config", "CACHE"], capture_output=True, text=True).stdout.strip())
        if not os.access(cache, os.W_OK):
            copy = TARGET / "em_cache"
            if not copy.exists():
                shutil.copytree(cache, copy, symlinks=True)
            environment["EM_CACHE"] = str(copy)
    return environment


def build_ngspice(source, environment):
    """Gives the directory of `libngspice.a`, and builds it if it is not there."""
    build = TARGET / "ngspice-wasm"
    libraries = build / "src/.libs"
    if not (libraries / "libngspice.a").exists():
        content = download(NGSPICE_SCRIPT)
        if hashlib.sha256(content).hexdigest() != NGSPICE_SCRIPT_SHA256:
            raise SystemExit(f"{NGSPICE_SCRIPT}: not the expected content")
        TARGET.mkdir(exist_ok=True)
        script = TARGET / "build_ngspice_wasm.sh"
        script.write_bytes(content)
        run(["sh", script, source, build], env=environment)
    return libraries


def packages():
    """The packages from crates.io that the program is built from."""
    command = ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TRIPLE]
    metadata = json.loads(run(command, capture_output=True, text=True).stdout)
    by_id = {package["id"]: package for package in metadata["packages"]}
    dependencies = {node["id"]: node["deps"] for node in metadata["resolve"]["nodes"]}
    found = {}
    pending = [id for id, package in by_id.items() if package["name"] == PROGRAM]
    while pending:
        id = pending.pop()
        if id in found:
            continue
        found[id] = by_id[id]
        for dependency in dependencies[id]:
            if any(kind["kind"] is None for kind in dependency["dep_kinds"]):
                pending.append(dependency["pkg"])
    return sorted((p for p in found.values() if p["source"]), key=lambda p: (p["name"], p["version"]))


def link_configuration(libraries, javascript):
    """Replaces the build script of `cuprite_wire_web` 0.11.0, which Cargo refuses for the published crate."""
    arguments = [
        "-sDEFAULT_TO_CXX",
        "-sALLOW_MEMORY_GROWTH=1",
        "-sMODULARIZE=1",
        "-sEXPORT_ES6=1",
        "-sEXIT_RUNTIME=1",
        "--js-library",
        str(javascript / "library.js"),
    ]
    # Strings of JSON are strings of TOML too.
    return "\n".join([
        f"[target.{TRIPLE}.cuprite_wire_web]",
        f"rustc-link-search = [{json.dumps(f'native={libraries}')}]",
        'rustc-link-lib = ["static=ngspice"]',
        f"link_args = {json.dumps(chr(9).join(arguments))}",
        "",
    ])


def licenses(source, emscripten, crates):
    """The notices of everything in the module, as text."""
    parts = [
        ("This program (reflow_hot_plate/LICENSE)", ROOT / "reflow_hot_plate/LICENSE"),
        ("This program (reflow_hot_plate/NOTICE)", ROOT / "reflow_hot_plate/NOTICE"),
        ("ngspice, linked into the module (COPYING)", source / "COPYING"),
        ("Emscripten, whose libraries are in the module (LICENSE)", emscripten / "LICENSE"),
        ("musl, the C library of Emscripten (COPYRIGHT)", emscripten / "system/lib/libc/musl/COPYRIGHT"),
        ("libc++ and other libraries of LLVM (LICENSE.TXT)", emscripten / "system/lib/libcxx/LICENSE.TXT"),
    ]
    for crate in crates:
        directory = Path(crate["manifest_path"]).parent
        files = sorted(file for file in directory.iterdir() if file.name.upper().startswith(("LICEN", "COPY")))
        if not files:
            raise SystemExit(f"{directory}: no license file")
        # One that we may choose: the MIT license.
        files = [file for file in files if "APACHE" not in file.name.upper()] or files
        parts += [(f"{crate['name']} {crate['version']} ({file.name})", file) for file in files]
    line = "=" * 100
    return "\n".join(f"{line}\n{title}\n{line}\n\n{file.read_text()}\n" for title, file in parts)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("directory", type=Path, nargs="?", default=ROOT / "out/reflow_hot_plate/web")
    parser.add_argument("--ngspice", type=Path, default=Path("/opt/ngspice-src"), help="the source of ngspice")
    arguments = parser.parse_args()
    directory = arguments.directory.resolve()

    environment = emscripten_environment()
    libraries = build_ngspice(arguments.ngspice, environment)
    crates = packages()
    [web] = [crate for crate in crates if crate["name"] == "cuprite_wire_web"]
    javascript = Path(web["manifest_path"]).parent / "js"

    configuration = TARGET / "web.toml"
    configuration.write_text(link_configuration(libraries, javascript))
    build = ["cargo", "build", "--release", "--locked", "-p", PROGRAM, "--target", TRIPLE]
    run([*build, "--config", configuration], env=environment)

    (directory / "cuprite").mkdir(parents=True, exist_ok=True)
    built = TARGET / TRIPLE / "release"
    files = [*(PAGE / "www").iterdir(), built / f"{PROGRAM}.js", built / f"{PROGRAM}.wasm", javascript / "coi-sw.js"]
    for file in files:
        shutil.copy(file, directory)
    for name in ["client.js", "layout.js", "worker.js"]:
        shutil.copy(javascript / name, directory / "cuprite")
    emscripten = Path(shutil.which("emcc")).resolve().parent
    (directory / "licenses.txt").write_text(licenses(arguments.ngspice, emscripten, crates))
    print(f"wrote {directory}")


if __name__ == "__main__":
    main()
