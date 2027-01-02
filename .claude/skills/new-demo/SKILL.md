---
name: new-demo
description: Add a demo to this repository, from the original KiCad project to the note to its author - the stages, the files outside the demo that must change with it, and the conditions for being finished. Use when starting a new demo, adding a board to one, or planning its stages.
---

# Adding a demo

The user chooses the original. One demo is one crate, in a directory of its own. `linear_lab_psu/` is the smallest one to
follow; `reflow_hot_plate/` shows several boards, symbols of our own and a firmware.

## Before the first commit

- License: read the `LICENSE` file, the README and the title block of the schematic; they may disagree. The demo gets the license of
  the original, the rewritten code included. Documents, scripts and firmware may have others: link to what cannot be copied.
- Record the commit of the original, and take every file from that commit.
- **Add `<demo>/original/** -text` to `.gitattributes` before `git add`** (and `libs/`, if there is one). Otherwise git changes the line ends of the
  original, and `frozen_files` of the `checks` skill keeps the wrong bytes from then on. After `git add`, compare:
  `git show :<path> | cmp - <the downloaded file>`.
- Look where the symbols and footprints come from. Files from KiCad's libraries, SnapMagic, SamacSys or Ultra Librarian are not
  copied. Footprints go to `footprints.toml`, with a hash, and are downloaded; a missing symbol is written from the datasheet,
  in `<demo>/symbols/`.

## Stages

Each stage is a branch and a pull request (the `pr` skill), and ends with a record in `.scratch.local/`: what was done, what was found, and
what the next stage should know. Problems and wishes for cuprite_wire go to `.scratch.local/feeds/`.

0. If something may make the demo impossible, such as the speed of a long simulation, try only that in `.scratch.local/` first.
1. The rewrite, equal to the original: circuit, ERC, snapshot, `refs.toml`, `differences.md`, `NOTICE`, README.
   - The names in the code tell the function. The references of the original are in `refs.toml` only.
   - Mistakes of the original stay in the circuit, and `differences.md` describes them.
2. CI (see below).
3. Simulations. Models are our own, from datasheet values with their source. Compare with what the author calculated or measured.
   Say which values are assumed. Do not loosen a test to hide an exceeded rating: expect exactly the known ones.
4. The note to the author, if the user wants one.

## Files outside the demo

| File | What |
|---|---|
| `Cargo.toml` | `members` |
| `.gitattributes` | see above |
| `README.md` | the table of demos, "Where to see a feature", the commands in "Running" and "Drawings", "Importing into pcbnew" if it has libraries, "Licenses" |
| `.github/workflows/ci.yml` | the same commands: compare, `export_original.py --check`, footprints, drawings. In a commit of its own, which the user pushes |
| `.claude/skills/checks/checks.sh` | the lists of demos in `jobs_list` and `footprint_jobs`. Not writable in the sandbox: draft it in `.scratch.local/manual_apply/` |
| `.devcontainer/` | what has to be installed, in `ci.yml` too |

To find the places, search for an existing demo: `git grep -n linear_lab_psu -- ':!linear_lab_psu' ':!Cargo.lock'`. In "Where to see a feature",
add only what the demo shows well and no row has yet, and check that the linked file really uses the name in the row.

## Finished when

- CI confirms that parts and connections are those of the original, with each intended difference listed with its reason.
- ERC has no violation without an explanation.
- The README alone tells what is the same, what is not, and which way of writing suits what ("Schematic or code?"). It begins by
  saying that the rewrite is unofficial and not made or endorsed by the author.

## The note to the author

Claude drafts it in `.scratch.local/`, the user posts it. Look first whether the original takes Discussions or only Issues.
Earlier ones are `.scratch.local/archive/*_author_note*.md`.

- Begin with the point: what was found, where, and what it does to somebody who builds the board. A report, not a question.
- It must be understood without opening a link. Background, and that an AI did the work, come after.
- Say that the values are simulated and nothing was measured on a real board.

The note and the change that it is about go into one pull request, also when the finding comes long after the demo:

1. Commit after the `checks` skill and push the branch, but do not open the pull request yet: CI runs only for pull requests and `main`.
   Do not write "not reported yet" in the repository: that goes to `plan.md`.
2. Links in the note to this repository have the hash of the pushed commit, not `main`. They work at once and after the merge. So do not
   amend or rebase this commit later.
3. The user posts the note.
4. Write in `differences.md` what was reported, with the link and the date, push it to the same branch, and open the pull request.

If the user does not want to post it, or only later, open the pull request without a word about a report. The link then goes into the next change of that demo.
