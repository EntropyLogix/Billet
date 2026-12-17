# Handoff: B188, round 01

## Summary

Cruise prints the full `blt-loop report ID` output after the closer's close line, then takes the next issue. When a run closes more than one issue, it prints one `Closed ID: ...` line per closed issue at the end with review rounds, sessions and wall time. `loop/README.md` describes this in the Navigator section.

## Changes

- `src/loop/report.rs`: split report rendering into `render`, `Report` and `Stats`; the `report` command prints `render` text; `Stats::line` formats the end line.
- `src/loop/cruise.rs`: after the closer closes an issue, write the report text and keep its stats; print one summary line per closed issue at the end when more than one issue was closed.
- `loop/README.md`: Navigator section says cruise prints the report after a close and the end lines for multiple closed issues, in Basic English.
- `tests/cli.rs`: test for reports after two close lines and end lines; test for no report when cruise stops before a close; assertions for one close, a skipped closed issue and a single-close run.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| After cruise closes an issue, it prints `blt-loop report ID` output as it is, then takes the next ID, by code | `src/loop/report.rs:839` (`render`); `src/loop/cruise.rs:1128-1132` writes the text after the closer's `closed` step line; `tests/cli.rs:12926` `loop_cruise_prints_the_report_after_each_close_and_end_lines` asserts `{close}{report}` equals the output of `blt-loop report ID` for both issues; `tests/cli.rs:12862-12868` checks the same after one close. |
| End of a run with more than one closed issue prints one line per closed issue: ID, review rounds, sessions, wall time | `src/loop/report.rs:801-816` (`Stats::line`), `src/loop/cruise.rs:988,1136-1140`; `tests/cli.rs:12934-12961` checks the output ends with one line per closed issue whose fields match the report header; `tests/cli.rs:12869` checks no end line when only one issue closed. |
| A cruise run that stops before a close prints no report | `tests/cli.rs:12966` `loop_cruise_prints_no_report_when_it_stops_before_a_close` asserts no `Run of ` and no `Closed ` after `changes needed`; `tests/cli.rs:12830-12831` checks the same in `loop_cruise_stops_after_changes_needed_and_goes_on`; `tests/cli.rs:13158` `loop_cruise_run_again_goes_past_a_closed_issue` checks run 2 starts at the next issue without a report for the already closed issue. |
| `loop/README.md` (`## Navigator`) says it, in Basic English | `loop/README.md:665-669`; the README gate tests in `cargo test --locked` passed. |
| Existing cruise behavior stays: closes two issues and takes the next; closer not done stops with no report | `tests/cli.rs` cruise suite: `cargo test --locked --test cli -- loop_cruise_` passed 15 tests. |
| Gates from the README pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `cargo +1.89 test --locked` passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked`: passed (14, 57, 623 passed with 1 ignored, 23).
- `cargo +1.89 test --locked`: passed (14, 57, 623 passed with 1 ignored, 23).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b188
Branch: b188-print-the-run-report-after-cruise-closes-an-issue
Fingerprint: HEAD 473ed1dc807b7183a028f6142441152c9b81c999 diff ec7ab6e31928 untracked e69de29bb2d1
Change: 70c91be3942f7c9de4325c683293b4b1aab6857b
Change base: 473ed1dc807b7183a028f6142441152c9b81c999
Change tree: d72851b821860a1a35a22eaaf45d27abfbbba39f
