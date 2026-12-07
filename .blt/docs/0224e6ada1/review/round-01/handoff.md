# Handoff: B122, round 01

## Summary

GNU Awk added a false `+` to report totals after the code read and added unset row counters. Count totals when the report reads each token value instead.

## Changes

- `loop/bin/loop`: `report_table` counts row and total values in `add`. The row output loop no longer adds unset counters. Test data and expected output did not change.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Find the cause and remove the dependence on Awk behavior | CI run 47830924972 shows that row counts match but totals have extra `+` marks. A probe of `report_table` reproduced this with GNU Awk 5.2.1 and not with mawk. GNU Awk gave an unset counter a small positive value when the code added it after a function call. |
| Fix both report tests | `tests/cli.rs:22969` and `tests/cli.rs:23074` compare the output with totals that have no extra `+`. With GNU Awk 5.2.1, only these two tests failed before the change. All 17 report tests passed after it. |
| Keep `+` for missing data | `tests/cli.rs:23000` checks `+` when a transcript is missing. `tests/cli.rs:22969` and `tests/cli.rs:23074` also check `+` when Codex cache write data is missing. All passed. |
| Pass on GitHub CI | Not verified for this change. The fix was not pushed. Both tests passed on macos-latest in run 47830924972 before the fix. Both tests are Unix-only, so windows-latest does not run them. |
| Pass the README gates | Format, Clippy and all 333 tests passed on local Linux. |

## Contract notes

None.

## Checks run

- With GNU Awk 5.2.1: `cargo test --locked --quiet --test cli loop_report` (before: 15 passed, 2 failed; after: 17 passed).
- With the normal `PATH`: `cargo fmt --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet`, and `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

B128: The `case-alias` receive test fails on macos-latest in CI run 47830924972. No receive code was changed.

Worktree: /config/workspace/Billet-b122
Branch: b122-make-the-loop-report-tests-pass-on-the-linux-ci
Fingerprint: HEAD 43ce80faebe8cf6eb0fe395992a7f515b0aff1e0 diff 8567f534521f untracked e69de29bb2d1
Change: 7a09726dcb40a9cd2b6f1e0404e9a774149556a2
