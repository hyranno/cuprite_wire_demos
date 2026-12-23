- Comments, commit messages and documents are written in English.
- `cuprite_wire` is used from crates.io only: no path or git dependency. Problems found in it go to the
  `findings.md` of the demo, with a workaround here.
- Do not change files in `*/original/` and `*/libs/`: they are third-party files, kept byte for byte.
- Do not copy files of KiCad's own libraries into the repository (CC-BY-SA).
- Do not correct mistakes of an original silently: keep the circuit, and describe them.
- Before committing: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and the commands in `README.md`.
- If something should be installed to the machine, write it to `.devcontainer/`.
- Claude leaves a sign as a co-author of commits, but not in other places.
