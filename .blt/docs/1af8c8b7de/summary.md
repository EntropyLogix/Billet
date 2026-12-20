# Archive: B154

## Work

Installed `blt-loop.exe` and its skill natively on Windows with PowerShell, without Git Bash.

- Updated `install.ps1` to run `__skill check` (for an alias) before writes, run `__skill install` for all agents (`claude,codex,agy,opencode`), and atomically copy `blt-loop.exe` next to `blt.exe`. Removed the Git Bash `Next:` line; `-NoLoop` still skips blt-loop.
- Added public `blt-loop --version` in `src/loop/main.rs`.
- Updated `README.md`, `loop/README.md`, `site/index.html`, and `packaging/notes/v1.5.3.md` to say Windows needs no Git Bash.
- Updated the PowerShell alias test and added tests for installing without Git Bash, `-NoLoop`, and `blt-loop --version` matching `blt --version` (`tests/cli.rs`).

## Decisions

- The person approved the conflict resolution recorded in `conflict-fix.diff` (rebase onto main).

## Rejected points

- `lead-1` (round 01): `blt.exe` stays installed when the skill step fails. The contract does not ask for all or nothing, and the order is the same as before.

## Commits

32fa9b668c79db76c46007958ff65f189295a078 Install blt-loop on Windows without Git Bash

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1af8c8b7de/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1af8c8b7de/review/round-01/conflict-fix.diff'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1af8c8b7de/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/1af8c8b7de/review/round-01/handoff.md'
