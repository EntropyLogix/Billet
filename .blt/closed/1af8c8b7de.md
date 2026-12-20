---
id: "1af8c8b7de"
number: 154
title: "Install blt-loop on Windows without Git Bash"
status: closed
priority: 2
depends_on: ["50887669ec"]
assignee: "dev"
defer_until: null
created_at: "2026-12-09T16:05:47Z"
updated_at: "2026-12-20T05:01:48Z"
closed_at: "2026-12-17T06:02:03Z"
release: "1.5.3"
claim_id: null
---

## Closing Summary

> Install blt-loop.exe and its skill on Windows with PowerShell, without Git Bash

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
- 2026-12-17 05:36:03 UTC submitted for review by dev
  summary: round 01: install blt-loop natively on Windows without Git Bash
- 2026-12-17 06:02:03 UTC closed: accepted in round 01

## Notes

- 2026-12-17 06:02:03 UTC closer: code commits: 32fa9b668c79db76c46007958ff65f189295a078 70e1d6a086e93b70e9170050226e230e403aeea0
- 2026-12-20 05:01:48 UTC archivist: archive: summary written

