# Handoff: B124, round 01

## Summary

Show one way to run blt-loop without a second run after an error.

## Changes

- Give one shell form with the skill path for each agent.
- Check that the skill text does not show a shell OR fallback. Check the new Claude Code path in the install test.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Run blt-loop once | `loop/SKILL.md:8-21`: `command -v` selects one branch before the command runs. Both branches use the same arguments. A nonzero result does not run the other branch. |
| Give the path for each agent | `loop/SKILL.md:15-19` lists all four paths. `tests/cli.rs:21114-21120` checks the installed text for a custom Claude Code path. |
| Do not show a shell OR fallback | `tests/cli.rs:16891-16897` removes the warning from the text and checks that no `||` remains. The test passed. |
| Pass the README gates | All four development commands below passed. Each full run passed 13 library tests and 321 CLI tests. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed.
- `cargo test --quiet --locked --lib --test cli`: passed.
- `cargo +1.89 test --quiet --locked`: passed.
- `git diff --check`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b124
Branch: b124-give-agents-one-form-to-run-blt-loop
Fingerprint: HEAD 43ce80faebe8cf6eb0fe395992a7f515b0aff1e0 diff a4a238707307 untracked e69de29bb2d1
