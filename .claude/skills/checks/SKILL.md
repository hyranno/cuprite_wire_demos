---
name: checks
description: Run the checks that this repository requires before a commit (cargo fmt, clippy and the commands of README.md), with the independent ones in parallel. Use before committing a change to code, circuits, tools or original files.
---

# Checks before a commit

    cargo fmt --check
    cargo clippy --all-targets -- -D warnings
    cargo build --locked && cargo test --locked --no-run
    bash .claude/skills/checks/checks.sh "$(mktemp -d)"

Build first: otherwise the parallel jobs wait for each other's builds. The script prints the status of each job, the end of the
log of each failed one, and the totals. It writes to `out/`. In the sandbox, pass `raw.githubusercontent.com` in `allowed_domains`:
the footprints that are not in the repository are downloaded.

- `README.md` is what people read and what CI follows. When its commands change, or a demo is added, change `checks.sh` too.
- The script also checks two rules of `CLAUDE.md`: the third-party files that main has are unchanged (`frozen_files`), and
  `cuprite*` in `Cargo.lock` comes from crates.io (`crates_io`).
- The script leaves out the drawings ("Drawings" in `README.md`) and the page (`tools/build_web.py`): run those when the change concerns them.
- For a change to documents only, `cargo fmt --check` and a look at the diff are enough.
