# Handoff: B172, round 03

## Summary

Fixed `D1`-`D3` from round 02: a closer is done only when `status` no longer gives `close ID --finish`; a cruise run on a closed issue with `--finish` pending runs the closer again (and can use the next closer agent after a limit message); a plain log line that starts with limit words and continues as prose is not a usage limit message; added the non-error JSON event test.

## Changes

- `src/loop/status.rs`: added `NextStep::Finish` and `close_finish_pending`; `next_step_kind` splits a closed issue with `close ID --finish` pending (`Finish`) from a closed issue with nothing left to do (`Closed`).
- `src/loop/cruise.rs`: `Role::Closer` is done only when the issue is closed and `status::close_finish_pending` is false; cruise runs the closer for `NextStep::Finish`; `limit_statement_rest` now returns the text after a limit phrase and `plain_limit_line` only accepts an empty/digit tail or a continuation hint, so prose after limit words does not match; added unit tests for prose and non-error JSON events.
- `src/loop/session.rs`: the closer role check allows a closed issue when `close ID --finish` is still pending, so cruise can retry or use the next closer agent.
- `tests/cli.rs`: cruise setup uses worktree mode with git identity for the closer's finish commit; the closer shim runs `blt-loop close --finish --summary done`, and `CRUISE_SKIP_FINISH=closer:claude` closes the issue without finishing; added tests for closer without finish, run again with finish left, and next closer after a limit message; test issues are added with `XDG_STATE_HOME` outside the repository so no untracked `xdg` file enters the handoff fingerprint.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (P2): Closer work is done only after `close ID --finish` | `src/loop/status.rs:692-706` (`NextStep::Finish`, `close_finish_pending`), `src/loop/cruise.rs:162-165` (`role_done`), `src/loop/cruise.rs:1095` (`Close` and `Finish`), `src/loop/session.rs:539-543`; `tests/cli.rs:12804` `loop_cruise_closer_without_finish_is_not_done` asserts `Step: closer first ..., not done`, no `closed` step, `Log:`, `Next:`, no `Step: dev second`, and `status_next(first)` gives `Next: blt-loop close first --finish (commits the files of first)`. `tests/cli.rs:12844` `loop_cruise_runs_closer_again_for_finish_left_on_a_closed_issue` runs again on the closed ID with finish left, asserts `Step: closer first ..., closed` then `Step: dev second ...`, and no `--finish` in `status_next(first)`. `tests/cli.rs:12888` `loop_cruise_uses_next_closer_after_a_limit_with_finish_left` asserts `Step: closer first, agent claude, ... usage limit` then `Step: closer first, agent codex, ... closed`. `tests/cli.rs:12597` `loop_cruise_run_again_goes_past_a_closed_issue` still asserts a closed ID with nothing left is skipped and the next ID runs. |
| D2 (P3): Agent prose with limit words is not a limit message | `src/loop/cruise.rs:257-367` (`limit_statement_rest`), `src/loop/cruise.rs:643-656` (`plain_limit_line`); `src/loop/cruise.rs:1215` `usage_limit_ignores_agent_prose_that_starts_with_limit_words` asserts `!usage_limit_bytes(b"Rate limited requests now get a clear message; I could not finish the handoff.\n", false)`, plus another prose line, `Claude AI usage limit reached|1765900000` and `Rate limited. Please try again later.` matching; `src/loop/cruise.rs:1134` `usage_limit_matches_real_agent_limit_messages` still passes. |
| D3 (P3): Non-error JSON event with a top-level limit message | `src/loop/cruise.rs:1235` `usage_limit_ignores_non_error_json_event_with_limit_words` asserts `!usage_limit_bytes(br#"{"type":"agent_message","message":"usage limit reached"}"#, false)` and the same with `result`; `cargo test --locked --quiet --bin blt-loop usage_limit_` passed (4 tests). |
| Gates | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0 (14 + 0 + 53 + 589 + 23 + 0 passed; 1 ignored). |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -q -- -D warnings`: passed (exit 0).
- `cargo test --locked --quiet`: passed (14 + 0 + 53 + 589 + 23 + 0 passed; 1 ignored in `tests/cli.rs`).
- `cargo test --locked --quiet --test cli loop_cruise_`: passed (13 passed).
- `cargo test --locked --quiet --bin blt-loop usage_limit_`: passed (4 passed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b172
Branch: b172-add-blt-loop-navigate-cruise-run-issues-with-a-stop-for-the-navigator-after-each-lead-decision
Fingerprint: HEAD ff328a999ebca7c431507fa80d17c232eea8d1e9 diff d7a53c7b095a untracked dc772f3be472
Change: 11a2d1e142ad86eaab54d98d7e057a96f077e8b0
Change base: ff328a999ebca7c431507fa80d17c232eea8d1e9
Change tree: 4b5e04a61e5d7f35301d0272de6568cba4412fce
