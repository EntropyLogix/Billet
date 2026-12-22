# Audit: B272, round 01 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B272` and `blt-loop status B272`: `Code: matches the handoff (HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 7d51f07e7a63 untracked e69de29bb2d1)`. Read as a diff of the worktree against `ea660dd` (all changes are not committed). Probes and mutants ran in a copy in `/tmp/b272-lead.jFFN`, not in the worktree.

## Findings

No new case groups past the gate report. One more case of the `gate-1` group, seen in the code (not by a probe), is under "Not verified". Verdicts on the gate findings are in `decision.md`.

## Verified claims

- Gate findings, checked by me:
  - `gate-1` case 1: by reading `src/loop/cruise.rs:461-500`. `consume_in_run` (line 475) moves `events.offset`. When the taken bytes have no reason, line 495 goes on with the steps only in `seen`. The wake check (lines 461-467) then calls `wake_return`, which does not print `seen`. Case 2: by reading. `consume_in_run` comes before the `stdout` write (lines 598-608). The order is the same as in the code before this change, but `--wait` now depends on it (see `gate-3`).
  - `gate-2`: checked by a probe for all 4 cases. (1) A run that ended before `cruise --wait`: the output starts with `Step: dev B1, ...` and has no `Reason:`. (2) Two `--wait --wake off` waiters at the end of a run: one prints only `Next: none`. (3) `cruise B1 --wait` with B1 closed: `Closed, not added: B1\nNext: none`, exit 0. (4) `cruise B1 --wait --wake 7`, wake after 1 s, dev sleeps 4 s: line 1 is `Reason: wake. Nothing needs an answer. Next: run blt-loop navigate cruise --wait --wake 7 again`, then `Run:`, `Profile:`, `Stops:`, `Added:`.
  - `gate-3`: checked by a probe. After `cruise B1 --wait` returned `Reason: stop` (changes needed), `cruise --wait` with a 1 s wake printed `Reason: wake. Nothing needs an answer. ...`, and `cruise --wait --wake off` was still running after 6 s, with B1 the only issue and stopped. `navigate cruise` without `--wait` returned with `B1  stop: changes needed`.
  - `gate-4`: by reading. `has_unread` (`src/loop/navigate/channel.rs:354`) reads without a lock. `message_seen = has_msg` (`src/loop/cruise.rs:498`) is set before `with_unread` takes the messages under the lock (line 651). A second reader can take them between the two.
  - `gate-5`: by reading. `ensure_cruise_driver` is called only before the loop (`src/loop/cruise.rs:1511, 1712, 2093`). The loop at lines 442-501 has no driver check. `wait_cruise_issue` has one (`src/loop/engine.rs:2617-2631`).
  - `gate-6`: mutants in the copy, `cargo test --locked --test cli loop_cruise_` (134 tests). (1) Closed IDs not used in wait mode (`if urgent || (mode.is_none() && !closed_ids...)`): all pass, survived. (2) `wake_duration` uses `from_secs(minutes)`: survived. Every wake test sets `BLT_LOOP_TEST_WAKE_SECONDS` (6 places in `tests/cli.rs`). (3) The `return_reasons(...).is_empty()` continue at line 495 removed: survived.
- My mutant, the usage limit not a reason (`limit_wait = mode.is_some() && has_reset_wait_line(&all)`): caught by `loop_cruise_wait_returns_for_a_usage_limit`. The other points with mutants are in the gate report. I did not run them again.
- Handoff tests: read `tests/cli.rs:83246-83548`. The assertions match the claims in the evidence table. They do not cover the cases in `gate-2`, `gate-3` and `gate-6`.
- README gates, in the worktree and the copy: `cargo fmt --all -- --check` exit 0. `cargo clippy --locked --all-targets -- -D warnings` exit 0. Full `cargo test --locked` in the copy (same code): 14 + 99 + 983 (1 ignored) + 23 passed.
- Navigator note 1 (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`): it passed in my full run. I agree with the gate that it does not call `navigate cruise`. This change does not cause it.
- `loop_cruise_retries_other_roles_over_own_in_progress_reports`: it failed 2 times in 3 runs alone on this branch, and 1 time in a `loop_cruise_` run (the run stops with `Stop: B1 round 01: failed` after `gate` and `audit-2` both `retry after exit code 1`). With `src/loop/cruise.rs`, `help.rs` and `text.rs` from `ea660dd`, it failed 2 times in 4. So it was flaky before this change, and B272 does not cause it.
- Navigator note 2 (two waits lose no stop, also a stop from before the wait or while a return was printed): not true now, by `gate-1` case 2 and `gate-3`.
- Contract notes: the issue has no `Contract notes:` IDs. The handoff says `None`.
- `navigate cruise stop --wait`: checked by a probe. It is refused with the usage and exit 2.
- First-round cases:
  - files (missing, unreadable, not made by the tool, empty): not used here, because the gate's probe checked a bad `events.offset` and missing `events` and `channel.jsonl`, and this change adds no file.
  - a tool or command failing in the middle of a change: checked by reading (`gate-1` case 2, `gate-5`). I made no new probe, because the gate's probes show it.
  - parallel work: checked by a probe (two waiters at the end of a run, `gate-2` case 2).
  - the repository (submodules, nested checkouts, renames, long histories): not used here, because `--wait` and `--wake` read only the cruise state files. The gate checked a linked worktree.
  - the system (another OS, git version, long paths, case): not used here, because the diff has no code for one platform only. The cruise tests are `cfg(unix)`, so on Windows the code was only read.
  - a run started again or stopped in the middle: checked by a probe (a run ended before the wait, and `cruise B1 --wait` for a closed ID, `gate-2` cases 1 and 3).

## Not verified

- One more case of the `gate-1` group, seen in the code: a waiter holds the steps it took in `seen` while it goes on waiting (line 495). If its process is killed then (an agent stops its background command), those steps are lost. A probe that kills the second waiter after its `consume_in_run` would confirm it. The decision item for `gate-1` covers this case.
- `--wait` on a Windows host (no test runs there).
