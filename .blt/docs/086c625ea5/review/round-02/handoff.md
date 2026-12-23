# Handoff: B279, round 02

## Summary

R1 done. Branch rebased on main (9def498) with autostash. Round 01 changes are kept.

## Changes

- R1, `loop_navigator_channel_broken_pipe_preserves_marks` in `tests/cli.rs`: `std::io::pipe()` makes the pipe, the read end is dropped before `spawn`, and the write end is the child's stdout. The `drop(child.stdout.take())` after spawn is gone. Non-zero exit and mark assertions are unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| R1 new form | `cargo test --test cli loop_navigator_channel_broken_pipe`: ok. |
| R1 old form fails when the drop is late | Old form with a 3 s sleep between spawn and drop: `assertion left != right failed: inbox must fail on broken pipe` (tests/cli.rs:85446), test failed in 3.28s. New form: ok. |

## Contract notes

## Checks run

- `cargo fmt`, `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo test -q`: all ok (cli 1050 passed, 1 ignored).
- Windows clippy not run again: the change is in a `#[cfg(unix)]` test.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b279
Branch: b279-do-not-let-cruise-tests-depend-on-a-fast-machine
Fingerprint: HEAD 9def4982ba15d76cb42f4e25667db5effa5ab5dc diff 61900594035a untracked e69de29bb2d1
Change: c9565f386171952098d31c4818d34f0b2e313b76
Change base: 9def4982ba15d76cb42f4e25667db5effa5ab5dc
Change tree: 1fd41fd3371a6bff7ee7421f9577763604dc79f6
