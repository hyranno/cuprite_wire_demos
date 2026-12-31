---
name: update-cuprite-wire
description: Move this repository to a new version of cuprite_wire - the changelog and the replies to our notes, the places that have the version, the comparison with the results before, and the workarounds to remove. Use when a new version of cuprite_wire is released, or when planning such an update.
---

# Update to a new version of cuprite_wire

Read `.scratch.local/plan.md` first. If more than the version changes, write the stages to `.scratch.local/cuprite_wire_<version>.md`,
one pull request each, so that the work can go on after a `/clear`.

1. **Read what changed.** All of `CHANGELOG.md` after our version, not only our wishes: breaking changes, features, fixes. It is in the crate
   (`/usr/local/cargo/registry/src/*/cuprite_wire-<version>/`, or `https://static.crates.io/crates/cuprite_wire/cuprite_wire-<version>.crate`),
   one file for all the crates, with the guides in `doc/`. Then `.scratch.local/feeds/replies/`, compared with the changelog.
2. **Record the results before**, in a directory of `.scratch.local/`: `out/*/board.net`, the JSON of the drawings, and the values
   that `cargo test -- --nocapture` prints.
3. **Change the version only**, with what breaks. Find the places with `git grep` for the old version: each `Cargo.toml`, `Cargo.lock`
   (`cargo update` for the crates of cuprite_wire only), `.devcontainer/Dockerfile` (`cargo-cuprite`), the README of the repository and of each
   demo, and `tools/build_web.py` (its URL, and the SHA-256 if the script changed). Statements about the past, such as "solved in
   0.10.0", stay, and so does `royalblue54l_feather/findings.md`.
4. **Compare with the record.** Each difference is explained by the changelog, or is a finding for `.scratch.local/feeds/`.
   Build the page too (`tools/build_web.py`, `reflow_hot_plate/web/check.mjs`): the `checks` skill leaves it out.
   If the JSON of a drawing changed, make the SVG ("Drawings" in `README.md`) and look at it. Compare the JSON of the hot plate as it is
   written without a skin.
5. **Remove the workarounds** that are no longer needed. Use a new feature only where it makes a demo better, and add it to
   "Where to see a feature" in `README.md`. Note those that were not used, and why. A change to `.github/workflows/` goes on a
   branch of its own, on top of the rest (skill `pr`), so the commands before it must also work with the old `ci.yml`.
6. **Clean up:** move the notes that are solved and their replies to `.scratch.local/archive/feeds_<old version>/`, write the record
   to `archive/`, and update `plan.md`.

The installed `cargo-cuprite` stays the old one until the container is rebuilt, and the sandbox cannot write to `/usr/local/cargo/bin`:
use `cargo install --root "$TMPDIR/cc" cargo-cuprite@<version>`, and ask the user to rebuild the container.
