# Audit: B251, round 04 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: `HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff a7300be1d549 untracked e69de29bb2d1`. `blt-loop fingerprint` in the worktree gave this result with no warnings. `git diff --check` passed. The diff from the base has 11 changed files and no new files. The issue has no `Contract notes:` IDs; the handoff says `None`.

## Findings

### lead-1 (P1) Accept still wins over a rework dev that the engine runs

- Kind: normal use
- Where: `src/loop/accept.rs:855,879`, `src/loop/engine.rs:1133-1134`, `src/loop/engine/driver.rs:676-681,933,1339`
- Problem: The round-04 guard knows a taken rework only by the token `changes-needed-rework=<run-id>|<round>`. The driver writes it only in `Mode::Cruise`, and only for the run that took the answer. So the same fault as round-03 lead-1 stays in two cases of the same group (accept while an engine run drives the dev of the next round after a `changes needed` round):
  1. `blt-loop work ID`: `changes needed` is not a stop in `work`; the engine runs `blt rework` and starts the dev of round 02 at once. No token is written (`changes_needed_rework_taken` returns false when the run kind is not `cruise`).
  2. A cruise stopped with `navigate cruise stop` and started again with `navigate cruise ID`: the new run has a new `run-id` and starts dev round 02 again (`dev 02 started again`), so the old token does not match.
  In both cases accept exits 0, sets round 01 to `accepted` and the issue to `review`. The running dev then writes a round 02 handoff, its `blt review` fails, and the closer closes round 01. The closed issue has a round 02 handoff with no submission and no decision (`round 02: no decision`), and the closer takes whatever code the dev of round 02 had changed by then.
- Reproduce: scratch copy of the worktree, probe tests with the `cruise_setup`/`cruise_prepare` fixture, `CRUISE_VERDICT_R01=changes needed` and `CRUISE_DEV_R02_GATE`.
  1. `blt-loop work B1`; wait until dev round 02 pauses (issue `claimed`, run `kind=work`, `state=running`, `engine=1`). `blt-loop accept B1 --reason "probe accept"` gives exit 0 and `accepted round 01 with changes not done: probe accept`. Open the gate. `session wait` shows `dev B1 ... round 02, handoff written`, `closer B1 ... round 01, closed`, `round 01: accepted`, `round 02: no decision`. The history has one submission and `closed: accepted in round 01`; `round-02/handoff.md` exists.
  2. `navigate cruise B1` stops at round 01 `changes needed`; `answer B1 rework`; wait until dev round 02 pauses (`changes-needed-rework=<old run-id>|01` in `engine`); `navigate cruise stop B1` (`Stopped: B1 (dev, round 02, session ended)`); `navigate cruise B1` again in the background; dev round 02 starts again and pauses (new `run-id`, `state=running`). Accept exits 0 with `accepted round 01 with changes not done: probe accept`. On release: `dev ... round 02, handoff written`, `closer ... round 01, closed`, `round 02: no decision`, history with one submission and `closed: accepted in round 01`.
- Expected: While an active run (`work` or `cruise`, also a cruise started again) runs or is about to start the dev of the next round after a `changes needed` round, accept refuses with no writes, as for the taken rework in round 04, until the next round is submitted or the run ends. Outside an active run, direct accept stays as it is. Tests for the `work` case and for the started-again cruise.

## Verified claims

- Round-03 D1 (same cruise run): `tests/cli.rs:61170` passes; it checks exit 2 with `already has the answer: rework.` for both callers, unchanged decision, issue fields, `run` and `engine` bytes, and then round 02 closes. Mutant M8 (driver does not record the token) fails it at `:61225`. Mutant M10 (token without round) and M9 (guard also outside an active run) fail `:61280` at `:8803`. The case group is not complete: see lead-1.
- Round-03 D2 (reopen): `tests/cli.rs:61395` passes; open and claimed refusals, unchanged round 01 and issue fields, then accept of round 02. Mutant M7 (no `issue.rounds > issue.reopen_rounds` in accept) fails it at `:61427`. `reopen_rounds` takes the last `reopened:` line (`src/loop/issue.rs:332-341`), so more reopens use the last one (read).
- Round-02 D1 queued answers: `tests/cli.rs:60837` passes; mutant M13 (no queued-answer check) fails it at `:60890`.
- Contract, stop offers accept: `tests/cli.rs:14479` checks the fresh stop block with `accept`, `rework`, `stop`. Mutant M1 (no accept in `answer_stop`) survives, but the stop is read back through `add_changes_needed_accept` (`src/loop/engine.rs:726-748`), which adds it again, so the shown block is the same; equivalent mutant, no finding. Mutant M2 (no accept on old stops) fails `:61063` at `:61112`.
- Contract, reason and changes not done in the decision: mutants M3 (no reason) and M4 (no list) fail `tests/cli.rs:58832` at `:58888` and `:58892`. M12 (navigator named as person) fails `:14479` at `:14522`.
- Contract, dev claim ends and the closer goes on: M5 (status stays `claimed`) and M6 (no accept from `claimed`) fail `:58832`. M11 (only `issue_at_stop` reads the stale stop) survives because accept clears the stop; the stronger M14 (`active_stop` keeps stale stops) fails `:14548` at `:14583`.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings` and `cargo test --locked --quiet` passed in the worktree: 14, 80, 906 (1 ignored), 23 passed, 0 failed. The named handoff tests ran in that suite.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. Built `blt`/`blt-loop` of the worktree, a new repository, round 01 `changes needed` and `blt rework`. With the decision missing, empty, mode 000, or with no `## Verdict`, accept exits 2 with `B1 is claimed: there is no review round to accept.`, status stays `claimed`, no transaction file. With the decision back, accept exits 0, status `review`, decision has `accepted`, the reason and `- D1 (P2) X`.
- Failure in the middle (all or nothing): not changed in round 04 (the handoff lists no change to `src/store/review_write.rs` or the save path); the fault tests `tests/cli.rs:60594,60649,60706,60763` pass in the full suite.
- Parallel work: checked by a probe; see lead-1 (`work` run and a second cruise against accept). The same-run case is in `:61170`.
- Repository (submodules, nested checkouts, renames, long histories): round 04 changes no Git check; the tests `:59990,59540` pass in the full suite. Long histories: checked by reading for reopen (last `reopened:` wins) and by `:61395`.
- System: Linux, the Git of this machine. Another OS, another Git version, long paths and case-folding file systems are not used here, because round 04 changes no path or Git code.
- Run started again or stopped in the middle: checked by a probe; lead-1 case 2 shows the gap. After `navigate cruise stop` without a new start, accept is allowed and the dev session is ended (`Stopped: B1 (dev, round 02, session ended)`), as in `:61280`.

## Not verified

I did not replay the developer's before-fix failures; mutants M7, M8 and M13 show the tests catch those faults. I did not check a fault where the `engine` file is lost while the cruise runs; it would make the token missing, as in lead-1.
