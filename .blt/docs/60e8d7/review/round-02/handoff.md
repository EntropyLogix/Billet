# Handoff: B78, round 02

## Summary

Fixes D1-D4 from round 01. The publish question now has its own stop message; a new test answers no to it; the token check test pins that `git fetch` did not run; README release step 1 is wrapped.

## Changes

- `packaging/release.sh`: `ask` takes an optional second argument, the stop message (default as before: `stopped: QUESTION not confirmed`). The publish question gives `not published; vX and its release stay; on vX, run later: cargo publish --locked` (D3).
- `README.md`: release step 1 wrapped at 80 characters (D4). The paragraph after the steps names both cases: an answer that is not `y` and a failed `cargo publish` (D3).
- `tests/cli.rs`: `ReleaseRun::run_answering(typed_before, no_to)` answers `n` to the question with the text `no_to`, and `y` to the others; `run` calls it with `None` (D1). New test `release_script_publishes_only_after_a_yes` (D1, D3). In `release_script_refuses_before_network`, a `git-log` stub dir logs `git fetch`; a positive run with a token shows the stub logs it; the no-token run expects only `gh auth status` (D2).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:18397` `release_script_publishes_only_after_a_yes`: exit 1, no `Next:`, `!calls.contains("cargo publish")`, calls end with `gh release view vX`, no `gh release delete`, local tag kept, 2 tag lines on origin. Passes. Mutant (ask moved after `cargo publish --locked \|\| fail ...`): test fails at `tests/cli.rs:18412` (`!calls.contains("cargo publish")`). File restored; `git diff` checked. |
| D2 | `tests/cli.rs:17842` `git-log` stub; `tests/cli.rs:17925` with token: calls `gh auth status`, `git fetch --quiet origin main`, `cargo fmt --check`; next run with no token: calls `gh auth status\n` only. Passes. Mutant (token check moved after the `ls-remote` `esac`): fails with left `"gh auth status\ngit fetch --quiet origin main\n"`, right `"gh auth status\n"`. File restored. |
| D3 | `packaging/release.sh:147-148`; the D1 test asserts `release: not published; vX and its release stay; on vX, run later: cargo publish --locked`. `README.md:531-534` names a not-`y` answer and a failed publish. |
| D4 | `awk 'NR>=505 && NR<=540 && length > 80' README.md`: no line. |
| Contract 1-4 (round 01) | Not changed in this round, except as above. `cargo publish --dry-run --locked --allow-dirty -q`: exit 0. |

## Contract notes

No `Contract notes:` in the header.

## Checks run

- `cargo fmt --check`: pass.
- `cargo clippy --locked --all-targets -q -- -D warnings`: no output, pass.
- `cargo test --locked -q`: all pass (210 in `cli`, 11 in another target, 0 failed).
- `cargo test --locked --test cli release_ -q`: 16 passed.
- `cargo publish --dry-run --locked --allow-dirty -q`: exit 0 (`--allow-dirty` because the work is not committed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b78
Branch: b78-publish-blt-to-crates-io
Fingerprint: HEAD 8fc26941b12266b1b36b73d7dd0b3638635ad41e diff ac708355d6d3 untracked e69de29bb2d1
Change: 8053d0004fdcea1456dfe4b286ff853402638591
