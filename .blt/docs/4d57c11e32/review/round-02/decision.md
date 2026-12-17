# Decision: B190, round 02

## Verdict

changes needed

## Changes

### D1 (P2) lead-1: `session stop` on a cruise issue leaves the queue

- Change: take the stopped issue out of the cruise queue when `session stop` stops an engine cruise issue (the same way `navigate cruise stop` and `answer stop` do), so `work ID` and `navigate cruise ID` work again. The command message and `Next:` must match what is allowed.
- Where: `src/loop/session.rs:1601-1660` (`session_stop`), possibly through `engine::remove_from_cruise_queue`.
- Proof: test: a cruise run with two active issues; `session stop` one; queue has no ID; `work ID` and `navigate cruise ID` both work; a mutant that keeps the ID fails the test.

### D2 (P2) lead-2: worktree preparation test does not test serialization

- Change: fix the git wrapper so it matches the real `git -C <main> worktree add ...` call (the current check looks at `$1 = worktree && $2 = add`), so the test overlaps the two preparations and fails when `dev-prepare.lock` is removed.
- Where: `tests/cli.rs:57680-57686`; keep the lock in `src/loop/session.rs:668-686`.
- Proof: `loop_engine_worktree_preparation_runs_one_at_a_time` passes normally and fails with `wt-overlap` and a long runtime when the lock block is removed (mutant from lead-2).

### D3 (P2) lead-3: test `answer stop` removes the cruise queue ID

- Change: add a test where an issue at a `stop`-taking stop (for example `not ready`) is answered `stop` while another issue runs; check the queue loses the ID, `work ID` starts and `navigate cruise ID` adds it again.
- Where: `tests/cli.rs` new test next to `loop_engine_stop_removes_id_and_modes_refuse_live_runs`; code `src/loop/engine/driver.rs:464-466`.
- Proof: deleting `remove_from_cruise_queue` in `process_answer` fails the new test.

### D4 (P2) lead-4: test `session wait ID` on a cruise issue waits and restarts the cruise driver

- Change: extend or add a test that kills the cruise driver during a role session and runs `session wait ID`; it must print the cruise events, restart the cruise engine and close the issue with one session per role. Do not accept plain `running` as proof.
- Where: `tests/cli.rs:57060` (`loop_engine_session_wait_on_cruise_issue_starts_no_work_driver`) or a new test; code `src/loop/engine.rs:906-908`.
- Proof: removing the cruise branch in `wait_work` fails the test; the issue closes and no work driver starts.

### D5 (P2) lead-5: test a closer question releases the close lock

- Change: add a test with two accepted issues where the closer of one asks a question and the closer of the other starts and closes while the first waits for the answer. Check the second does not print `waits for the close of <first>`.
- Where: `tests/cli.rs` next to `loop_engine_closer_question_stop_and_session_answer`; code `src/loop/engine/driver.rs:553-555`.
- Proof: removing the `release_run` call at the question stop fails the test.

### D6 (P2) lead-6: cruise prints a stop block when the event is lost

- Change: when the stop file exists but the event file has no `Stop:` block (for example after a crash between `write_stop` and `append_events`), `navigate cruise` or the restarted driver prints the block from the stop file, as `wait_work` already does (`engine.rs:983-989`); `Next:` must follow the block.
- Where: `src/loop/cruise.rs:255-336` (`wait_cruise`) and/or the driver restart path.
- Proof: test with a stop file, empty events, dead driver, then `navigate cruise` prints `Stop:` and the answer command; status and wait agree.

### D7 (P3) lead-7: duplicate IDs on add

- Change: dedupe the `--` IDs in the add path before `to_add` and `append_queue`, as the new-run path does with `seen`, so `navigate cruise B2 B2` prints one `Added: B2` and no false `Already in the run: B2`.
- Where: `src/loop/cruise.rs:410-451`.
- Proof: test with duplicate IDs while a run is active.

### D8 (P3) lead-8: empty role and round in `navigate cruise stop`

- Change: give `Stopped:` a non-empty role and round when there is no session (for example round `00` from the issue for a preparation stop, and a defined role or phrase), per design V6.
- Where: `src/loop/cruise.rs:663-709`.
- Proof: test stopping an issue at `preparation` prints no `(, round , ...)`.

### D9 (P3) lead-9: README lowercase `next:`

- Change: `next:` -> `Next:` in the Navigator paragraph.
- Where: `loop/README.md:666`.
- Proof: read the line; no lowercase label in README sections.

### D10 (P3) lead-10: design T5 missing `Next:` for `designer=maybe`

- Change: add `/ Next: blt-loop answer B14 prepare designer=needed|no|done architect=needed|no|done contract-audit=needed|no|done auditors=lead|extra --reason TEXT` to the `designer=maybe` bullet of T5. Designer text only; no code change.
- Where: `.blt/docs/4d57c11e32/design.md:345`.
- Proof: T5 has a `Next:` for every listed refusal; the answer test already prints this line.

### D11 (P3) lead-11: `answer again` at a failed rework stop in cruise

- Change: make `again` at the `failed` stop from a failed `blt rework` run the rework again (as `work` does), or make both modes behave the same way; do not silently return to the `changes needed` stop without another rework attempt.
- Where: `src/loop/engine/driver.rs:413-431`, `:474-497`, `:1034-1053`.
- Proof: test with the failing `blt` wrapper in cruise: after `answer again`, `blt rework` is called again (and the mode test or a new test covers both modes); the old mutant fails.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

No contract or scope point needs a decision. The issue description does not change. Contract points changed by the person's decision: none. Reports used: the round-02 lead report only; no other auditor report (header: no other auditor reports).

## Sources

- `blt show B190`; `.blt/docs/4d57c11e32/design.md`; `.blt/docs/4d57c11e32/architecture.md`; `.blt/docs/4d57c11e32/contract-audit.md`; `.blt/docs/4d57c11e32/review/round-02/handoff.md`; `.blt/docs/4d57c11e32/review/round-01/decision.md`; `.blt/docs/4d57c11e32/review/round-01/audit-lead.md`; `.blt/docs/4d57c11e32/review/round-01/audit-2.md`.
- Gates run in `/config/workspace/Billet-b190` with default `TMPDIR`: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (all pass; cli 693 passed, 1 ignored; no `_engine` process left).
- Probes and mutants in `/config/workspace/Billet/tmp/b190-audit/` (deleted at the end).
