# Decision: B272, round 02

## Verdict

changes needed

## Changes

### D1 (P1) A waiter whose stdout is not read stops no engine step (lead-1)

- Change: a `--wait` return does not hold `cruise.events.guard` or the end lock while a write to `stdout` can block. The issues of the run go on and the engine writes its events while the reader of the pipe is slow or stopped. Keep D1 of round 01: a wait takes only what it printed, two waiters print each step once, a failed write loses no step and no stop.
- Where: `src/loop/engine.rs` `print_peeked_in_run`, `src/loop/cruise.rs` `wait_return`.
- Done when: a test starts `--wait` with a pipe that nobody reads, adds more output than the pipe holds, and shows that the issue still goes on (for example it closes) before the pipe is read; then the pipe is read and every step is in it once. The tests of round 01 D1 still pass.

### D2 (P3) No `blt` calls every second while no stop waits (lead-2)

- Change: the check for an unanswered stop (round 01 D3) does not start `blt` for each issue about once a second for the whole wait. For example, it runs only while a printed stop waits for an answer, or much less often. Behavior of round 01 D3 stays.
- Where: `src/loop/cruise.rs` `wait_for_reason`, `stopped_state`.
- Done when: the D3 tests of round 01 pass, and the handoff gives the number of `blt` calls of a 10 s wait of one issue with no stop (now 22; plain cruise: 2).

### D3 (P3) Line 1 of an end return names the reasons of its events (lead-3)

- Change: a `--wait` end return names the same reasons for the same printed events, also when the run ended before the wait or an old end is printed before a new run: `closed`, `usage limit`, `stop` and the others of its events, then `end`. Use one function for the end return of a wait (`wait_end_return` and `ended_run_read` do the same work), so the reasons are made in one place.
- Where: `src/loop/cruise.rs` `ended_run_read`, old-end return in `attempt`, `wait_end_return`.
- Done when: `loop_cruise_wait_after_an_ended_run_starts_with_the_reason_and_ends_with_next` checks line 1 `Reason: closed, end`, and the old-end test checks that line 1 names `closed`.

## Rejected points

| Point | Reason |
| --- | --- |
| Make the slow mutant test fail fast (peak hours test waits for the 50 minute wake) | The mutant is caught; the test fails, only late. No change. |
| Make the code smaller (navigator question 3) | Not a required change. D3 joins `wait_end_return` and `ended_run_read`. `twoway` (same as `engine::bytes_contain`) and the double check in the `--wake` parse may go when the developer works on these lines; no contract point is lost. |

## Decided by the person

- No contract points changed. The person was not asked: no item changes the contract or the scope.

## Sources

- Reports used: `audit-lead.md` (lead, finished). No other auditor report in this round.
- `lead-1`: accepted, D1.
- `lead-2`: accepted, D2.
- `lead-3`: accepted, D3.
