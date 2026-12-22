# Handoff: B272, round 03

## Summary

D1, D2, D3 of round 02 done. Wait return no longer holds the end lock or `events.guard` while it writes to stdout. The check for a stop uses cached issue state, so `blt` is called 4 times in a 10 s wait. One function makes the end return of a wait.

## Changes

- D1 (`src/loop/engine.rs`): new lock `read.guard` (sibling of `events.guard`), taken only by readers: `print_peeked_in_run`, `consume_in_run`, `take_cruise_end` (kept in `CruiseEnd`, dropped in `finish_cruise_end`). Order: read lock, then end lock, then events guard. `print_peeked_in_run` takes the read lock, checks end file and offset under end lock and events guard, lets both go, writes stdout, then takes both again to write the offset and record shown stops. The engine never takes the read lock. A failed write returns before the offset moves: no step lost.
- D2 (`src/loop/cruise.rs`): `stopped_state` reads issues once per wait (`KnownStates`, `cached_state`) and then reads only state files. `run_stops` and `cruise_issues_remain` are no longer used by it.
- D3 (`src/loop/cruise.rs`): `read_ended_run` sends a `--wait` to `wait_end_return`; `ended_run_read` is now plain cruise only (no `reason` flag). The old end printed at a replace names `return_reasons` of its events.
- Smaller: `twoway` removed (uses `engine::bytes_contain`); `--wake` parse has one check.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 pipe nobody reads | `tests/cli.rs` `loop_cruise_wait_with_a_pipe_nobody_reads_does_not_stop_the_issue`: waiter with unread pipe, 1500 filler lines + usage limit line; gate opens; `wait_until` the run `end` file exists before the pipe is read; then output read: first line `Reason: usage limit`, filler lines 00000, 00750, 01499 and the limit line each once across both returns. Passes. |
| D1 fails without fix | I put the old body of `print_peeked_in_run` back (locks held across the write) and ran `cargo test --test cli loop_cruise_wait_with_a_pipe`: failed after 124 s at `wait_until` "the issue goes on while the pipe is unread". Fix restored. |
| D1 round 01 tests | `cargo test --locked`: all `loop_cruise_wait_*` pass (two waiters print once, closed stdout loses no stop, union test). |
| D2 blt calls | `loop_cruise_wait_without_a_stop_calls_blt_only_a_few_times`: 10 s wait of one issue, no stop: 4 calls (`--version`, `check --json`, `show B2 --json` twice). Round 02 value 22 (lead). I did not run the old code again. Round 01 D3 tests pass. |
| D3 | `loop_cruise_wait_after_an_ended_run_starts_with_the_reason_and_ends_with_next` checks line 1 `Reason: closed, end`; `loop_cruise_wait_that_replaces_an_unread_end_starts_with_the_reason` checks line 1 `Reason: closed, end`. |
| Smaller code | `twoway` and the second `--wake` check removed; tests for `--wake` pass. |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: clean.
- `cargo clippy --locked --all-targets -- -D warnings`: clean.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: clean.
- `cargo test --locked`: all pass (cli: 999 passed, 1 ignored; others pass).

## Disputed

None. Not changed: the end return (`finish_cruise_end`) still writes while it holds end lock and events guard; the run is over then, so no step waits on it.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b272
Branch: b272-let-cruise-wait-in-the-background-until-there-is-a-reason-to-return
Fingerprint: HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 1930ea13245b untracked e69de29bb2d1
Change: ef46f0991d325da99388a27fe4553b615078e249
Change base: ea660dde884cfaf0928936036d6828aead0256d5
Change tree: 3d23e71dd7a7265d5b4d48d50eb27fd7f6a9337b
