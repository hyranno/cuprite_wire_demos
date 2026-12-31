#!/bin/bash
# Moves from a merged branch to the new main without writing to the working tree.
set -eu
branch=$(git branch --show-current)
[ -n "$branch" ] || { echo "HEAD is detached"; exit 1; }
git fetch origin main
git merge-base --is-ancestor HEAD origin/main || { echo "$branch is not merged into origin/main"; exit 1; }
git merge-base --is-ancestor main origin/main || { echo "the local main has commits of its own"; exit 1; }
git diff --quiet origin/main -- || { echo "the files differ from origin/main:"; git diff --stat origin/main --; exit 1; }
git update-ref refs/heads/main origin/main
git symbolic-ref HEAD refs/heads/main
git reset --quiet --mixed origin/main
# Cannot remove the branch's section in .git/config in the sandbox; that error is harmless.
[ "$branch" = main ] || git branch -d "$branch" || true
git log -1 --oneline
