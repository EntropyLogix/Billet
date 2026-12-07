# Handoff: B124, round 02

## Summary

Keep the fallback path in one shell word, even when it has spaces.

## Changes

- Quote the full fallback path. Show how to keep path characters and use `$HOME` for a leading `~/`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| One form and four paths | `loop/SKILL.md:8-23` gives one `command -v` form, the same `ARGS` in both branches, four paths, and the rule against `||`. |
| Test for no `||` fallback | `tests/cli.rs:16891-16897` removes the rule text, then checks that no `||` remains. The test passed. |
| D1: installed path with a space | Installed with `sh loop/install.sh --claude` and `CLAUDE_CONFIG_DIR` set to a scratch path ending in `claude config`. With no `blt-loop` on `PATH`, ran the form from the installed skill with `flow` in `/bin/sh` and `/bin/bash`. Both printed the flow table and exited `0`. |
| D1: default paths and no retry | Ran the form in `/bin/sh` and `/bin/bash` for all four paths with a `HOME` that had a space, with and without `blt-loop` on `PATH`. For no args (exit `0`) and `receive 2` (stub exit `37`), all 32 cases logged one call to the right stub, with the same args and exit code. |
| README gates | All four README gates passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed.
- `cargo test --quiet --locked --lib --test cli`: passed, 13 library tests and 321 CLI tests.
- `cargo +1.89 test --quiet --locked`: passed.
- `git diff --check`: passed.
- `git status --short` after the probes: only `loop/SKILL.md` and `tests/cli.rs` changed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b124
Branch: b124-give-agents-one-form-to-run-blt-loop
Fingerprint: HEAD 43ce80faebe8cf6eb0fe395992a7f515b0aff1e0 diff eef0bb2f67a7 untracked e69de29bb2d1
Change: f074504e6492cdb14aa46c1e643cac16a5844aac
