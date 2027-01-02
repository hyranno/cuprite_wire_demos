---
name: pr
description: Push a branch, open its pull request, watch CI, and return to main after the merge, in the ways that work with this repository's token and sandbox. Use before any git push, gh pr create or CI check, when a workflow file changed, and after the user merges a pull request.
---

# Pull requests in this repository

Claude pushes and opens the pull request; the user merges. Commit first, with the `checks` skill. If a draft in
`.scratch.local/manual_apply/` belongs to the change, ask the user to apply it before the commit, and wait.

If the change has a finding to report to the author of an original, the report is posted after the push and before the pull request:
see "The note to the author" in `.claude/skills/new-demo/SKILL.md`.

## Push and open

1. Branch from main: `git branch --no-track <branch> main && git switch <branch>`, and check it with `git branch --show-current`.
2. Stage files by name, never with `git add -A`. After committing, look at `git log -1`: do not retry a failed commit with
   `--amend`, which would rewrite the previous commit.
3. `git push origin <branch>`, without `-u`: `.git/config` is read-only in the sandbox.
4. `gh pr create --title ... --body ...`, not `--fill`, which copies the co-author line into the body.
   `gh pr edit` is denied, so get the body right first.

- **A commit that changes `.github/workflows/`** cannot be pushed with Claude's token. Commit it, on a branch of its own if the rest
  can go first, ask the user for `! git push origin <branch>`, then open the pull request yourself.
- A force push works only as `git push --force-with-lease --force-if-includes` (`.claude/hooks/guard-git-push.py`).
- "Authentication failed", 401 or 403: a rebuilt container loses the login. Point the user to `.scratch.local/github-auth.md`.
- Write git commands plainly. Do not hide a command that is denied behind a variable or a script.

## Watch CI

Run in the background, then end the turn with one short line and wait for the notification:

    bash .claude/skills/pr/watch-ci.sh

It waits for every run of the commit at HEAD, prints the conclusions, and fails unless all are `success`. (`gh pr checks` does not
work with this token.) Read the conclusions before reporting. Fix failures and push again without waiting for the user.

- Logs of a failure: `XDG_CACHE_HOME=$TMPDIR/cache gh run view <run> --log-failed`, with
  `results-receiver.actions.githubusercontent.com` in `allowed_domains`.
- A job that fails with no steps and an empty log never got a runner. `gh run rerun` is denied: ask the user for
  `! gh run rerun <run> --failed`.
- If a CI job is renamed, the branch protection waits for the old name; the user changes it.

## After the merge

    bash .claude/skills/pr/after-merge.sh

It moves to the new main without writing files, because `git checkout` fails halfway in the sandbox when `.claude/` differs, and
deletes the merged branch. If it stops because the files differ, ask the user for `! git checkout main && git pull`.
Then update `.scratch.local/plan.md` with the number of the pull request.
