- Comments, commit messages and documents are written in English.
- `cuprite_wire` is used from crates.io only: no path or git dependency. Notes for its developers
  (problems, wishes) go to `.scratch.local/feeds/`, one file for each topic, with a workaround here.
  `royalblue54l_feather/findings.md` is a finished record that the READMEs cite: do not add to it.
- Do not change files in `*/original/` and `*/libs/`: they are third-party files, kept byte for byte.
- Do not copy files of KiCad's own libraries into the repository (CC-BY-SA).
- Do not correct mistakes of an original silently: keep the circuit, and describe them.
- Before committing: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and the commands in `README.md`.
- If something should be installed to the machine, write it to `.devcontainer/`.
- Claude leaves a sign as a co-author of commits, but not in other places.
