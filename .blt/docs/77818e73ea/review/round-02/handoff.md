# Handoff: B172, round 02

## Summary

Fixed all five items from round 01 (`D1`-`D5`): `blt-loop navigate cruise` now skips closed issues and goes on to the next ID; `usage_limit` reads the tail of the log line by line (JSON error events, `AGY_ERROR:`, CLI/HTTP error lines, and anchored limit lines with continuation hints) so quoted prose, code, and tool output do not trigger a fallback agent; added CLI and unit tests covering `D1`-`D4` and killed mutants M10 and M11; updated the `loop/README.md` example command to `blt-loop navigate cruise B1 B2 --profile one` in a fenced `sh` block.

## Changes

- `src/loop/status.rs`: added `NextStep::Closed` and early return in `next_step_kind` when `issue.status == "closed"`.
- `src/loop/cruise.rs`: handled `NextStep::Closed => break` in the issue loop; replaced substring `usage_limit` matching with `usage_limit_bytes` / `classify_log_line` over the last 4 non-empty lines in the last 64 KB; added unit tests `usage_limit_matches_real_agent_limit_messages` and `usage_limit_ignores_quoted_prose_tool_output_and_other_errors`.
- `loop/README.md`: put `blt-loop navigate cruise B1 B2 --profile one` in a fenced `sh` block in the Navigator example.
- `tests/cli.rs`: added test env hooks in `CRUISE_AGENT` and four integration tests (`loop_cruise_run_again_goes_past_a_closed_issue`, `loop_cruise_stops_not_done_when_limit_words_are_only_quoted`, `loop_cruise_keeps_done_work_even_with_a_limit_message_in_the_log`, `loop_cruise_stops_when_closer_ends_without_closing`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (P1): Run again goes past a closed issue | `src/loop/status.rs:684,691-694` (`NextStep::Closed`), `src/loop/cruise.rs:967`; `tests/cli.rs:12533` `loop_cruise_run_again_goes_past_a_closed_issue` asserts run 1 closes `first` and stops on `second` with `changes needed` and `Next:`, and run 2 prints no `close ... --finish` or step for `first`, starts with `Step: dev <second>, agent claude, round 02, handoff written`, and closes `second`. |
| D2 (P2): Only a usage limit message from the agent starts the next agent | `src/loop/cruise.rs:661-728`; unit tests `src/loop/cruise.rs:1102,1140` cover Claude, Codex, Agy, HTTP 429/529, continuation hints, quoted prose, `item.completed`, non-error `result`, indented lines, Rust compiler errors, and non-limit errors; `tests/cli.rs:12592` `loop_cruise_stops_not_done_when_limit_words_are_only_quoted` asserts `not done`, `Log:`, `Next:`, no `usage limit` or second agent for both plain prose and Codex `item.completed`; `tests/cli.rs:12355,12386` pass. |
| D3 (P2): Test limit message with work done; mutant M10 killed | `tests/cli.rs:12654` `loop_cruise_keeps_done_work_even_with_a_limit_message_in_the_log` asserts `handoff written`, no `usage limit` or `codex`, and `closed`; in a copy under `tmp/b172-r02-mut`, mutant M10 (checking `usage_limit` before `role_done` in `run_role`) failed this test (exit 101). |
| D4 (P2): Test closer ends without closing; mutant M11 killed | `tests/cli.rs:12692` `loop_cruise_stops_when_closer_ends_without_closing` asserts `Step: closer ..., not done`, `Log:`, `Next:`, no step for `second`, `first` status `review` and `second` status `open`; in a copy under `tmp/b172-r02-mut`, mutant M11 (`Role::Closer` always `Some("closed")`) failed this test (exit 101). |
| D5 (P3): Full command in the README example | `loop/README.md:641-647` shows `blt-loop navigate cruise B1 B2 --profile one` in a fenced `sh` block because `tests/cli.rs:21500,21752-21771` (`loop_shows_people_only_the_usage_forms`) rejects inline backticked `blt-loop ...` spans that use concrete arguments instead of placeholder usage forms; both `loop_shows_people_only_the_usage_forms` and `loop_navigator_role_text_and_docs` passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked --quiet`: passed (14 + 0 + 51 + 586 + 23 + 0 passed; 1 ignored in `tests/cli.rs`).
- `cargo test --locked --test cli -- loop_shows_people_only_the_usage_forms loop_navigator_role_text_and_docs`: passed (2 passed).
- Mutants M10 and M11 in `tmp/b172-r02-mut`: both failed their target tests (exit 101), temporary directory removed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b172
Branch: b172-add-blt-loop-navigate-cruise-run-issues-with-a-stop-for-the-navigator-after-each-lead-decision
Fingerprint: HEAD ff328a999ebca7c431507fa80d17c232eea8d1e9 diff d884e30c6938 untracked 607a07c801fe
