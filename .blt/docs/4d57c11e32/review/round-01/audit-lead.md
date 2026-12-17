# Audit: B190, round 01 (lead)

## Verdict

changes needed

## Code state

Header: `Code: matches the handoff (HEAD bc18b82c... diff 77c3dac653eb untracked e69de29bb2d1)`. I changed no file of the worktree. The handoff has `Contract notes: None`, so no contract note ID is missing.

## Findings

### lead-1 (P1) Tests leave `_engine` processes; no test checks it

- Kind: normal use
- Where: `tests/cli.rs` (no engine cleanup or check; only `SessionGuard`/`KillPid` for sessions); issue note of the navigator (09:43): "Every test must stop each engine it starts ... A test must check that no engine process stays after it. Needed before accept."
- Problem: after the dev run and the auditor's run, `ps` shows `target/debug/blt-loop _engine cruise` (pid 2580233, started 10:26, cwd `/tmp/billet-tests/run-.../scratch/cruise-again-.../Proj`), a detached engine of a test. `grep` in `tests/cli.rs` finds no guard that stops engines or asserts none stay. The handoff does not mention this requirement.
- Reproduce: `ps -eo pid,lstart,args | grep '[_]engine'` after `cargo test --test cli`.
- Expected: every test that starts an engine stops it, also on failure; a check fails the test when an engine of its project stays.

### lead-2 (P1) = audit-2 finding 2-1: `session wait` on a cruise issue starts a work driver

- Kind: normal use
- Where: `src/loop/session.rs:1360` (`engine` is true for `kind=cruise`), `src/loop/engine.rs:887-888` and `:668-686` (`ensure_work_driver` has no `run_kind()` check).
- Problem: I confirmed by code read. A second driver runs the same issue, and roles start twice (audit 2 probe: two lead and two closer sessions, two commits). The tool's own `Next:` for a refused `session start` leads to this command.
- Expected: no work driver for an issue of a cruise run; one session per step.

### lead-3 (P2) = 2-2: stopped issue stays in the cruise queue

- Kind: normal use
- Where: `src/loop/cruise.rs:409`, `:626`, `:650`; `driver.rs:133`.
- Problem: confirmed by code read (`queue.contains(id)` refuses the add). Contract V6 and V3 say stop takes the issue out of the run. After `work ID` the cruise driver may drive the issue too.
- Expected: stop removes the ID from the queue; `navigate cruise ID` adds it again; the two modes refuse each other for a live run.

### lead-4 (P2) = 2-3: reopen then new cruise run: no report, old stats line

- Kind: normal use
- Where: `src/loop/engine.rs:572-585` (`reset_issue_state` list has no `reported`, `statsline`, `stopped`), `driver.rs:523`, `:314-317`.
- Problem: confirmed by code read of the list. Expected: a new run clears them; each close appends the report.

### lead-5 (P2) = 2-4: `session stop` on an engine run writes a `failed` stop

- Kind: normal use
- Where: `src/loop/session.rs:1608-1625`, `driver.rs:588-705`.
- Problem: race between the kill and the `stopped` state; the person sees a `failed` block whose answer lines are refused. Not reproduced by me; I rely on audit 2 probe O (see Not verified).
- Expected: a stopped run shows no `failed` block.

### lead-6 (P2) = 2-5: failed `blt rework` loops silently in work mode

- Kind: forced failure
- Where: `src/loop/engine/driver.rs:581-582`, `:1008-1009`, `:432`.
- Problem: confirmed by code read: `let _ = engine::run_blt(... "rework" ...)`; the state stays `review`, so each tick repeats it. Expected: `failed` stop; the answer is not lost.

### lead-7 (P2) = 2-6, 2-7, 2-8, 2-9, 2-13: missing tests for contract points

- Kind: normal use
- Where: `tests/cli.rs`.
- Problem: mutants survive for: answered issue goes first (2-6); closer question stop (2-7); auditors stop for `review` with no full note (2-8); `go-to-dev` answer note (2-9); worktree preparation one at a time (2-13). The tests are named in the contract's visible behaviour ("each has a test"). I accept the mutant results of audit 2; I did not repeat them.
- Expected: one test for each, as in the audit 2 text.

### lead-8 (P2) = 2-10, 2-11, 2-12: missing tests for the close lock

- Kind: normal use
- Where: `tests/cli.rs`, `src/loop/close.rs:1616-1783`, `close_lock.rs:118-246`.
- Problem: every close form taking a free lock (2-10), archive forms waiting (2-11), lock free when the driver is gone (2-12) have surviving mutants.
- Expected: tests as in audit 2.

### lead-9 (P3) = 2-14, 2-15, 2-16

- Kind: forced failure / normal use
- Where: `engine.rs:216-220` with `driver.rs:250-252`; `cruise.rs:546-562`, `:600-712` with `driver.rs:150-152`; `answer.rs` refusal texts against design T5.
- Problem: unreadable stop file stops the run with no answerable block; a missing queue leaves a stuck run; refusal texts are not in design T5.
- Expected: as in audit 2. For 2-16 the choice (change design T5 or the code) is in the decision.

## Verified claims

- Audit 2 is complete and its findings are of good quality. I did not rerun gates; the header says the code is the handoff code, and audit 2 ran `cargo fmt --check`, `clippy -D warnings`, and `cargo test` on it (all pass, cli 678). I did not repeat them. Gate claim: not verified by me.
- Findings 2-1, 2-2, 2-3, 2-5: checked by reading the lines named above.
- Leaked engine (lead-1): checked by `ps` and `/proc/2580233/cwd`.
- Handoff claim on one mode test (`loop_modes_same_steps_and_stops`): I did not run it; audit 2 mutant `M1` caught it.
- First-round cases (files, failing tool, parallel work, repository, system, rerun): not used by me beyond audit 2; its probes cover empty stop file (2-14), failed rework (2-5), killed driver (restart test, probe D), two closers (probe E), missing queue (2-15). Other OS and case-insensitive file systems: not tested by anyone.
- Mutants: made by audit 2 (list in its report); I made none myself, because audit 2 covers every behaviour point and I judged a second pass of the same mutants to add nothing.

## Not verified

- Probe O (2-4) and probe K (2-5 count of 26 calls): I did not rerun; a rerun of the named probe confirms.
- Windows, long paths and case-insensitive file systems.
