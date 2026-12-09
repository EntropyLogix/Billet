---
id: "1af8c8b7de"
number: 154
title: "Install blt-loop on Windows without Git Bash"
status: open
priority: 2
depends_on: ["50887669ec"]
assignee: null
defer_until: null
created_at: "2026-12-09T16:05:47Z"
updated_at: "2026-12-09T16:05:47Z"
closed_at: null
release: null
claim_id: null
---

In 1.5.1 blt-loop is a native program, but on Windows the skill is still installed with `loop/install.sh` in Git Bash: `install.ps1` puts the files in place and prints that step as `Next:`.

## Change

- `install.ps1` installs `blt-loop.exe` and the skill for all agents (Claude Code, Codex and Devin, Antigravity CLI, Antigravity 2.0) itself, in the same places as `loop/install.sh`, without Git Bash.
- `--no-loop` still skips blt-loop.
- README and the release notes say that Windows needs no Git Bash.

## Done when

- A test on Windows CI runs `install.ps1` with no Git Bash on PATH and finds `blt-loop.exe` and the skill in every agent folder; `blt-loop --version` matches `blt --version`.
- The gates from the README pass.


## History

- 2026-12-09 16:05:47 UTC approved

## Notes

