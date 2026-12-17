# Decision: B190, round 01

## Verdict

changes needed

Answers of the person (through the navigator): 2-16 is text only in design T5 (designer), no code change; the issue description does not change; the developer starts at once for every other point.

## Changes

| ID | Place | Change | Proof |
| --- | --- | --- | --- |
| lead-1 | `tests/cli.rs` | Each engine test stops its engines (also on failure) and checks none stays | Run `cargo test --test cli`, then `ps` shows no `_engine`; a test fails when one stays |
| lead-2 (2-1) | `engine.rs` `ensure_work_driver`, `session.rs` `session_wait` | A work driver never starts for an issue of a cruise run | Test: `session wait` on a cruise issue starts no driver; one session per role |
| lead-3 (2-2) | `cruise.rs` stop | Stop takes the ID out of the queue; add works again; work and cruise refuse each other for a live run | Test: stop, then `navigate cruise ID` starts it; `work ID` after stop does not give two drivers |
| lead-4 (2-3) | `engine.rs` `reset_issue_state` | Clear `reported`, `statsline`, `stopped` | Test: close, reopen, new run prints the report and a new stats line |
| lead-5 (2-4) | `session.rs` `session_stop`, `driver.rs` | A stopped run writes no `failed` block | Test: `session stop` then wait/status show no `failed` |
| lead-6 (2-5) | `driver.rs` three places | A failed `blt rework` gives a `failed` stop; the answer is kept | Test with a failing `blt` wrapper: one stop, no loop |
| lead-7 | `tests/cli.rs` | Tests for 2-6, 2-7, 2-8, 2-9, 2-13 | The mutants of audit 2 fail them |
| lead-8 | `tests/cli.rs` | Tests for 2-10, 2-11, 2-12 | The mutants of audit 2 fail them |
| lead-9 | 2-14, 2-15 | Bad stop file is treated as missing; run start all or nothing, an empty queue ends the run, `stop` clears a run with no issues | Tests |
| lead-9 | 2-16 | Add the refusal texts to design T5 (designer, text only; no code change) | `design.md` T5 lists them |

Contract points changed by the person's decision: none (no description change).

## Rejected points

None.
