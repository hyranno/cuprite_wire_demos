#!/usr/bin/env python3
"""PreToolUse hook for Edit/Write: keep the files that must not change as they are.

Denied are `<demo>/original/` and `<demo>/libs/` (third-party files, kept byte for byte) and
`royalblue54l_feather/findings.md` (a finished record that the READMEs cite).

It is not a deny rule of the permissions, because those also become write restrictions of the
sandbox, where git has to be able to write these files. So it does not see what Bash commands do:
`.claude/skills/checks/checks.sh` finds those changes before a commit.
"""

import json
import os
import sys

THIRD_PARTY = {"original", "libs"}
FINISHED = {"royalblue54l_feather/findings.md"}


def deny_reason(project, path):
    """Return why `path` must not be edited, or None if it may be."""
    relative = os.path.relpath(os.path.realpath(path), os.path.realpath(project))
    parts = relative.split(os.sep)
    # Only directly in a demo: `.scratch.local/<prototype>/original/` is free to change.
    if len(parts) > 2 and parts[0] != ".." and parts[1] in THIRD_PARTY:
        return (
            f"{relative} is a third-party file, kept byte for byte. Describe its mistakes in the "
            "demo's README instead; copy new third-party files with cp or git, not by writing them."
        )
    if "/".join(parts) in FINISHED:
        return (
            f"{relative} is a finished record. Notes for the developers of cuprite_wire go to "
            ".scratch.local/feeds/."
        )
    return None


def main():
    event = json.load(sys.stdin)
    path = (event.get("tool_input") or {}).get("file_path")
    if not path:
        return
    cwd = event.get("cwd") or "."
    project = os.environ.get("CLAUDE_PROJECT_DIR") or cwd
    reason = deny_reason(project, os.path.join(cwd, path))
    if reason:
        json.dump(
            {
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "deny",
                    "permissionDecisionReason": reason,
                }
            },
            sys.stdout,
        )


if __name__ == "__main__":
    try:
        main()
    except Exception as e:  # fail open, but make the bug visible
        print(f"guard-frozen-files hook error: {e!r}", file=sys.stderr)
        sys.exit(1)
