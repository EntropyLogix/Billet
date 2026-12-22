# Decision: B272, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Take events from disk only when they are printed (gate-1)

- Change: `events.offset` and the stop marks move only for events this waiter writes and flushes to `stdout`. A waiter that goes on waiting, returns a wake, or is stopped takes no event on disk. A failed `stdout` write loses no step and no stop.
- Where: `src/loop/cruise.rs` `wait_cruise` (lines 461-500, 598-608), `wake_return`.
- Done when: tests show that (1) two `--wait` waiters across a reason, then a step with no reason, then a wake of the second waiter print every step once in the union of all outputs; (2) a `--wait` with `stdout` closed at its return, then a new `--wait`, returns again for the same stop.

### D2 (P1) Line 1 of every --wait return is `Reason: ...` (gate-2)

- Change: as in the navigator note for gate-2. Line 1 of every `--wait` return is `Reason: ...`, also for a run that ended before the wait, a second waiter at the end of a run, an ID that is already closed, and an old unread end before a new run. Lines about a start, an add or a change come after line 1. `Next:` is last. A wake is one line only when there is nothing else to print. With such lines, the wake is line 1 and the `Next:` is the last line.
- Where: `src/loop/cruise.rs` `ended_run_read`, the `print_run_gone` calls in `wait_cruise`, `to_add.is_empty()` and `old_end.taken` returns, `wake_return`.
- Done when: a test for each of these 5 returns checks line 1 and the last line.

### D3 (P1) An unanswered stop in the run (gate-3)

- Change: as in the navigator note for gate-3. When a stop that was already printed is not answered, `--wait` goes on while another issue of the run can still move. When no issue can move, it returns at once with `Reason: stop` and names the stopped issues. A wake never says that nothing needs an answer while a stop waits; it names those issues.
- Where: `src/loop/cruise.rs` `wait_cruise` loop and `wake_return`.
- Done when: tests show (1) a one-issue run with a printed stop: `--wait --wake off` returns at once with `Reason: stop` and the ID; (2) a two-issue run where one is stopped and one runs: the wait goes on, and a wake names the stopped issue and does not say `Nothing needs an answer`.

### D4 (P1) A message is a reason only when this waiter takes it (gate-4)

- Change: `--wait` returns for `message` only when it takes the unread messages under the channel lock, or for a channel error. If another reader took them and there is no other reason, it goes on waiting. When a return prints messages, `Reason:` names `message`.
- Where: `src/loop/cruise.rs` lines 444-449, 495-499, 551-554, `emit_cruise_with_shared`.
- Done when: a test with two `--wait --wake off` waiters and one message shows that only one returns with the message, and the other goes on waiting.

### D5 (P1) Start a dead driver again during a wait (gate-5)

- Change: while `--wait` waits and `cruise/end` is not there, it checks the driver and starts it again with `ensure_cruise_driver`, as `wait_cruise_issue` does.
- Where: `src/loop/cruise.rs` `wait_cruise` loop.
- Done when: a test kills the driver during `--wait` and the run goes on to its end with no wake.

### D6 (P2) Tests for the points that mutants broke (gate-6)

- Change: add tests that catch the 3 mutants in the gate report: (1) `Reason: closed` when one issue of a two-issue run closes and the other still runs, and a `Reason: end` with no `closed` (after `navigate cruise stop`); (2) `--wake MINUTES` read as minutes, with no `BLT_LOOP_TEST_WAKE_SECONDS` (for example, check the time the wait is set to); (3) two waiters across a reason in the middle of a run: one returns for it, the other waits for a later reason, and both have a `Reason:` line 1.
- Where: `tests/cli.rs`.
- Done when: each of the 3 mutants fails a test.

### D7 (P3) Documents and role text after D2 and D3

- Change: `loop/README.md`, `loop/roles/navigator.md` and the help say what D2 and D3 decide: a wake is one line only when nothing else is printed, a wake names stopped issues, and `--wait` returns at once when no issue can move past a stop. Basic English.
- Where: `loop/README.md`, `loop/roles/navigator.md`, `src/loop/text.rs` if needed, snapshots.
- Done when: `tests/loop_prompts` passes and the texts match the behavior.

## Rejected points

| Point | Reason |
| --- | --- |
| Fix `loop_cruise_retries_other_roles_over_own_in_progress_reports` | It is flaky also on `ea660dd` without this change (2 failures in 4 runs), so it is out of this issue. The navigator may add an issue for it. |
| Navigator note 1, `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` | It does not call `navigate cruise`, and it passed in the full runs of the gate and the lead. No change. |

## Decided by the person

- No contract points changed. D2 and D3 follow the navigator notes of 2026-12-22 21:45:34 UTC (for gate-2 and gate-3), which clarify the contract and add no new scope. The navigator stands in for the person here.

## Sources

- Reports used: `audit-gate.md` (gate, finished), `audit-lead.md` (lead).
- `gate-1`: accepted, D1 (with the killed-waiter case from `audit-lead.md`).
- `gate-2`: accepted, D2.
- `gate-3`: accepted, D3.
- `gate-4`: accepted, D4.
- `gate-5`: accepted, D5.
- `gate-6`: accepted, D6.
