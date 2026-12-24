# Handoff: B288, round 02

## Summary

Fix both round-01 findings. `recorded_fingerprint_text` reads only the last line that starts with `Fingerprint:`, and returns `None` when that line has no valid value. New tests cover a malformed value and a later malformed line.

## Changes

- `src/loop/issue.rs:278`: `recorded_fingerprint_text` finds the last line that starts with `Fingerprint:` and parses it with `fingerprint_value`. A last line without a valid value gives `None`.
- `tests/cli.rs:63196`: `loop_fingerprint_with_a_malformed_value_is_refused` covers the lead-1 case group: bad `HEAD` token, bad `diff` token, bad `untracked` token, missing `untracked` token, wrong keyword.
- `tests/cli.rs:63238`: `loop_fingerprint_reads_only_the_last_line` covers lead-2: a valid line and a later malformed line (`Fingerprint: broken` or a bad value).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| lead-1: a malformed value is refused as for a missing handoff | `tests/cli.rs:63196` `loop_fingerprint_with_a_malformed_value_is_refused`: each malformed line makes `status` print `Code:  WARNING: the handoff has no fingerprint; the audited code state is unknown.` with no `CHANGED` warning, `close` refuse with `the code of B1 is not the code of the last handoff.` plus that warning, and `accept` refuse with `the round-01 handoff of B1 is missing.`. Command `cargo test --locked -q --test cli loop_fingerprint_with_a_malformed_value_is_refused`: 1 passed. |
| lead-1 case group: malformed value | Cases `tests/cli.rs:63204` bad `HEAD` token, `:63205` bad `diff` token, `:63206` bad `untracked` token, `:63207` missing `untracked` token, `:63208` wrong keyword. All are in `loop_fingerprint_with_a_malformed_value_is_refused`. |
| lead-1 proof: fails when the `untracked` hex check is removed | Removed `if !is_fingerprint_token(untracked) { return None; }` in `fingerprint_value`, ran `cargo test --locked -q --test cli loop_fingerprint_with_a_malformed_value_is_refused`: failed at `tests/cli.rs:63212` for `Fingerprint: HEAD 14062256ada721c4248574dcef3cc61848fe2d2b diff 53f69a242fb6 untracked zz`; status printed `Code:  WARNING: CHANGED since the handoff.`. Restored the check. |
| lead-2: read only the last `Fingerprint:` line | `src/loop/issue.rs:278` `recorded_fingerprint_text` uses `.rev().find(|line| line.starts_with(b"Fingerprint:"))` and `.and_then(fingerprint_value)`. `tests/cli.rs:63238` `loop_fingerprint_reads_only_the_last_line`: a valid line followed by `Fingerprint: broken` or a bad `HEAD` value makes `status` print the no-fingerprint warning with no `matches the handoff`, and `close` refuse with that warning. Command `cargo test --locked -q --test cli loop_fingerprint_reads_only_the_last_line`: 1 passed. |
| lead-2 proof: fails without the fix | Replaced `recorded_fingerprint_text` with `.rev().find_map(fingerprint_value)`, ran `cargo test --locked -q --test cli loop_fingerprint_reads_only_the_last_line`: failed on the status assertion for `Fingerprint: broken`; status printed `Code:  matches the handoff (...)`. Restored the fix. |
| Round-01 contract tests still pass | `cargo test --locked -q --test cli loop_fingerprint`: 7 passed. |

## Contract notes

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked -q`: first run failed 2 engine tests with `Text file busy` at `tests/cli.rs:88673` (`loop_engine_stops_when_program_is_missing`, `loop_engine_work_starts_next_role_after_install_of_same_version`); both passed alone, and the full rerun passed: 1076 passed, 1 ignored, 23 passed.
- `cargo +1.89 test --locked -q`: 1076 passed, 1 ignored, 23 passed.

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet-b288
Branch: b288-read-only-the-value-of-the-fingerprint-line-in-a-handoff
Fingerprint: HEAD 6aafbf27a73715441c87ca6091346eaa05f4946f diff 236e3486a16a untracked e69de29bb2d1
Change: de5be65e58687c698e659fbdad07554af81558c9
Change base: 6aafbf27a73715441c87ca6091346eaa05f4946f
Change tree: a910ff7b29fa9e491b145c081dbaa0f8602b9fff
