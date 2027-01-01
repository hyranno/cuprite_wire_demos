#!/usr/bin/env python3
"""Prunes the build directories under `target/`; the devcontainer runs it when it starts.

`sweep_target.py [--dry-run] [TARGET]` removes the build units not used for 30 days, then the oldest ones until `target/`
fits in 20 GB. cargo compiles a removed unit again when it is needed.

These are the rules of `cargo xtask sweep` of cuprite_wire (xtask/src/sweep.rs), which is not in its crates, with a larger
limit for the many crates here. cargo keeps each unit in `<profile>/build/<package>/<hash>/` and the incremental caches in
`<profile>/incremental/<crate>-<hash>/`. cargo-sweep (0.8.0) knows only the former layout (`deps/`, `.fingerprint/`).
"""

import argparse
import fcntl
import os
import shutil
import stat
import sys
import time
from pathlib import Path

MAX_AGE = 30 * 24 * 60 * 60  # seconds
# In bytes, a file with several hard links counted for each. One build of everything here is about 16 GB (January 2027): with a
# limit below that, each start would remove units in use.
MAX_SIZE = 20 * 1000**3

# The lock that cargo holds on a profile directory (such as `target/debug`) while it builds there.
BUILD_LOCK = ".cargo-build-lock"


def find_profiles(target):
    """The directories that have BUILD_LOCK."""
    for directory, subdirectories, files in os.walk(target):
        if BUILD_LOCK in files:
            yield Path(directory)
            # The units have no profile inside.
            subdirectories[:] = [name for name in subdirectories if name not in ("build", "incremental", "deps")]


def find_units(profile):
    for pattern in ("build/*/*", "incremental/*"):
        for path in profile.glob(pattern):
            if path.is_dir() and not path.is_symlink():
                yield path


def last_use(unit):
    """The latest use of the unit, as far as the file system tells.

    cargo reads the fingerprint of a unit that it uses again, and `relatime` records such a read once a day at least. For a
    directory only the modification counts: listing it, as this script does, is an access.
    """
    latest = 0
    for path in [unit, *unit.glob("*"), *unit.glob("*/*")]:
        data = path.lstat()
        latest = max(latest, data.st_mtime)
        if not stat.S_ISDIR(data.st_mode):
            latest = max(latest, data.st_atime)
    return latest


def size_of(directory):
    """The total length of the files. What cargo removes meanwhile, in a profile that is skipped, counts as 0."""
    total = 0
    for parent, _, files in os.walk(directory):
        for name in files:
            try:
                total += os.lstat(os.path.join(parent, name)).st_size
            except FileNotFoundError:
                pass
    return total


def gigabytes(size):
    return f"{size / 1e9:.1f} GB"


def sweep(target, dry_run):
    """Returns the `deps/` directories of the former layout, which are left alone."""
    locks = []  # open until the units are removed, so that cargo does not build there meanwhile
    units = []
    former_layout = []
    for profile in find_profiles(target):
        lock = open(profile / BUILD_LOCK, "rb")
        locks.append(lock)
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            print(f"sweep: skipping {profile}: cargo is building there")
            continue
        if (profile / "deps").is_dir():
            former_layout.append(profile / "deps")
        units += [(last_use(unit), size_of(unit), unit) for unit in find_units(profile)]

    total = size_of(target)
    print(f"sweep: {gigabytes(total)} in {target}")
    now = time.time()
    removed = freed = 0
    for used, size, unit in sorted(units):
        if now - used <= MAX_AGE and total <= MAX_SIZE:
            break
        if not dry_run:
            shutil.rmtree(unit)
        total -= size
        freed += size
        removed += 1
    for lock in locks:
        lock.close()
    verb = "would remove" if dry_run else "removed"
    print(f"sweep: {verb} {removed} directories ({gigabytes(freed)}), leaving {gigabytes(total)}")
    return former_layout


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("target", nargs="?", type=Path, default=Path(__file__).resolve().parents[1] / "target")
    parser.add_argument("--dry-run", action="store_true", help="only print what would be removed")
    args = parser.parse_args()
    if not args.target.is_dir():
        print(f"sweep: {args.target} does not exist")
        return
    former_layout = sweep(args.target, args.dry_run)
    if former_layout:
        sys.exit("sweep: not pruned, the layout of an older cargo; remove by hand: " + ", ".join(map(str, former_layout)))


if __name__ == "__main__":
    main()
