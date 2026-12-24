# Handoff: B288, round 01

## Summary

Read the fingerprint value by its form (`HEAD H diff D untracked U`). Text after the value on the line does not change the value. A line with no valid value is ignored as before.

## Changes

- `src/loop/issue.rs:243`: `fingerprint_value` reads the six fields of the value and returns only `HEAD H diff D untracked U`. `recorded_fingerprint_text` (`:278`) finds the last valid `Fingerprint:` line.
- `src/loop/issue.rs:282`: `recorded_fingerprint` uses `recorded_fingerprint_text`; close, status, audit headers, report and engine stops read the trimmed value through it.
- `src/loop/accept.rs:592`, `:916`: accept checks and handoff checks use `recorded_fingerprint_text`.
- `tests/cli.rs:63164`: a remark after the value still matches and the issue closes.
- `tests/cli.rs:63196`: a changed hash with a remark is refused.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| A test with a remark after the value closes | `tests/cli.rs:63164` `loop_fingerprint_with_a_remark_after_the_value_closes`: handoff line `Fingerprint: <value> (untracked new.txt is in the handoff code)` makes `status` print `Code:  matches the handoff (<value>)` with no `CHANGED` warning, `close` print the same `Code:` line, and `c.finish(0)` runs all closer steps and asserts the issue is closed. Command `cargo test --locked loop_fingerprint_with_a_remark -- --nocapture` passes. |
| A test with a changed hash is refused | `tests/cli.rs:63196` `loop_fingerprint_with_a_changed_hash_and_remark_is_refused`: changed last hash digit plus `(remark)` makes `status` print `WARNING: CHANGED since the handoff` with `handoff: <changed>` and `now: <actual>`, and `close` refuse with `the code of B1 is not the code of the last handoff.` plus both lines; repository and handoff state are unchanged. Command `cargo test --locked loop_fingerprint_with_a_changed_hash_and_remark_is_refused -- --nocapture` passes. |
| A line with no such value is refused as today | `fingerprint_value` (`src/loop/issue.rs:243`) requires `HEAD`, a hex hash or `none`, `diff`, a hex token, `untracked`, and a hex token; missing or malformed lines return `None`. Existing tests `loop_accept_refusals_leave_files_unchanged` (`tests/cli.rs:61979`) cover missing and `Fingerprint: none` as a missing handoff. |
| Audit and status header read only the value | `src/loop/status.rs:864` uses `issue::recorded_fingerprint`; `src/loop/review_role.rs:1131` prints `status::code_state`; both use the parsed value, verified by the status assertion in `tests/cli.rs:63164`. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked -q`: all pass (14, 162, 1074 passed, 1 ignored, 23).
- `cargo +1.89 test --locked -q`: all pass (14, 162, 1074 passed, 1 ignored, 23). One earlier run hit a `Text file busy` race in `loop_engine_cruise_does_not_call_other_version_with_dev`; the test passed alone and the full rerun passed.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b288
Branch: b288-read-only-the-value-of-the-fingerprint-line-in-a-handoff
Fingerprint: HEAD 6aafbf27a73715441c87ca6091346eaa05f4946f diff 5a317d5c26c2 untracked e69de29bb2d1
