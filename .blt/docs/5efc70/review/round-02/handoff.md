# Handoff: B98, round 02

## Summary

Round 02 fixes D1 to D6 of `round-01/decision.md`. Only `loop/bin/loop` (`report_data`, `report_tokens`), `loop/README.md` (`### Report`) and `tests/cli.rs` changed for them.

## Changes

- D1: `loop_sessions_that_end_together_both_stay_recorded` waits until the file has two lines that are not `supervisor` lines.
- D2: `report_data` sorts the rows (`$S`) by first start, then line number.
- D3: `report_tokens` gives `n/a` when a selected file is not readable (`[ ! -r ]`) or when no file has a first `{` line that parses as a JSON object.
- D4: new test for a wait that overlaps a part of another session.
- D5: `report_data` drops a line whose `started`, `part_started`, `ended` (role lines) or `run` (supervisor lines) cannot be read (`def good`).
- D6: "started again" only when the previous session of the role and round (by start) has exit a number other than 0, `stopped` or `gone`. README `### Report` says it.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | Test binary run 16 times at once with `--exact loop_sessions_that_end_together_both_stay_recorded`: 16 ok. `cargo test --locked` passes. |
| D2 | `loop_report_lists_rows_in_the_order_of_the_first_start`: lines `dev`, `audit-2`, `lead` give rows `dev`, `lead`, `audit-2`, `supervisor`, `Total`. With `sort_by(.n)` back in `report_data` the test fails (run). |
| D3 | `loop_report_shows_n_a_for_a_transcript_that_cannot_be_read`: file mode 000 and file `garbage` give `n/a` in four cells; a file with JSON and no answers gives `0`; `Total` has `+`; `r.text()` asserts exit 0. |
| D4 | `loop_report_counts_a_wait_that_overlaps_a_part_of_another_session`: header `wall time 4m00s, active 3m20s, waiting 40s, other 0s`. With `($wt \| span)` instead of `($wt \| cut($act))` the test fails (run). |
| D5 | `loop_report_leaves_out_a_line_with_a_time_that_cannot_be_read`: bad `started`, `ended` `""`, bad `part_started`; the good row stays, exit 0, standard error empty; only a bad line gives `no sessions yet`. |
| D6 | `loop_report_starts_again_only_after_a_session_that_did_not_end_well`: designer, contract-auditor, designer gives `sessions failed or started again: 0`; `gone` then again gives `dev 01 started again`. Existing cases in `loop_report_splits_the_wall_time_in_three` pass. |
| Contract text | `blt show B98` has the D6 text; README `### Report` has it too. |

## Contract notes

- CA1 (P3, "No time is `0s`"): done in round 01, no change (`waiting 0s` in `loop_report_splits_the_wall_time_in_three`).

## Checks run

- `cargo fmt --check`: clean
- `cargo clippy --locked --all-targets -- -D warnings`: clean
- `cargo test --locked`: 13 and 237 tests passed, 0 failed

## Disputed

- D3 reads "none of its lines is JSON" from the first line that starts with `{` of each file (`grep -m 1`), not from every line: a rollout can be 2 GB, so the file is not parsed twice. A file whose first `{` line is bad but later lines are good gives `n/a`.
- D3: if one of several files of a session (a subagent file) cannot be read, the whole session gives `n/a`, not a part sum.
- Not verified: the report was run only on fixtures, not on a real run.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b98
Branch: b98-print-a-run-summary-with-tokens-after-blt-loop-work
Fingerprint: HEAD 6524163acd711b73a2c1c49f17f7ad2413c75724 diff 400475b90f4e untracked e69de29bb2d1
