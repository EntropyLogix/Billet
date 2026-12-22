# Audit: B251, round 03 (lead)

## Verdict

changes needed

## Code state

The diff from the base has 11 changed files and no new files. The worktree still matches the handoff: `HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff f35cd6336e59 untracked e69de29bb2d1`. `blt-loop fingerprint` gave that result without warnings. `git diff --check` passed. The worktree status stayed the same. There are no contract notes.

## Findings

### lead-1 (P1) Accept can win after cruise starts rework

- Kind: normal use
- Where: `src/loop/accept.rs:826-875`, `src/loop/engine/driver.rs:660-681,718-728,1278-1299,2094`
- Problem: The check for a queued answer ends when cruise removes the answer file, not when the choice stops taking effect. While the dev is in round 02, the registry still shows round 01 as the last submitted round. If the dev has not edited code yet, accept changes the round 01 decision and returns the issue to `review`. The active dev can still write a round 02 handoff; cruise then closes round 01, leaving round 02 without a decision.
- Reproduce: In a test cruise, stop at round 01 `changes needed`. Run `blt-loop answer B1 rework --reason "earlier choice"`. Hold the dev for round 02 just after `Step: dev B1, agent claude, round 02, started`, before it edits code or submits. The answer file is gone. Run `blt-loop accept B1 --reason "later choice"`. It exits 0, changes the round 01 verdict to `accepted`, and prints `Next: blt-loop close B1`. Let the dev finish. The log shows a round 02 handoff and a round 01 close.
- Expected: A rework answer for this stop wins even after the driver takes it. Refuse the later accept without changing the decision or the dev claim; let rework finish and submit the next round.

### lead-2 (P1) Accept changes a past decision after reopen

- Kind: normal use
- Where: `src/loop/accept.rs:826-838,979-987`, `src/loop/issue.rs:329-340`
- Problem: Accept uses the last submitted round even if it predates the most recent reopen. The old decision is replaced and the current claim goes to `review` without a submission for the new work.
- Reproduce: Make a round 01 `changes needed` decision. Close the issue with `blt close B1 --reason "not doing this now"`, then `blt reopen B1 --reason "new work"` and `blt claim B1 --by dev`. Do not submit a new round. Run `blt-loop accept B1 --reason "take new work"`. It exits 0, sets round 01 to `accepted` and the current issue to `review`. The only submission in the history is before the reopen.
- Expected: Refuse because the reopened issue has no review round to accept. Keep the old decision, the new claim, and the issue history unchanged.

## Verified claims

- Contract: `tests/cli.rs:14471` shows all three choices, saves the navigator reason and both changes not done, moves the issue out of `claimed`, and closes round 01. `:58824,58953` check direct person accept from `claimed` and `review`, including the reason, the changes not done, and the closer. `:58844-58847` checks the refusal for a never-reviewed claim; lead-2 shows the reopened case that it misses.
- Round-02 D1: `tests/cli.rs:60829` proves the refusal for queued `rework` and `stop` for both callers, no writes by accept, and the driver applying the queued answer. `:60938` keeps answers for another kind or round. `:60975` refuses a late `answer` after accept and drops an old answer before the closer. The scratch probe in lead-1 shows the missing case after the driver takes `rework`.
- Round-02 D2: `tests/cli.rs:61055` checks one accept choice beside `rework` and `stop`, the old stop in status and cruise, and the reason, changes not done, and close. A scratch probe also used the original stop occurrence with an old event block, marker, and cursor, as if the old stop had already been shown. The same assertions passed.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. With no decision, an unreadable decision, an empty decision, or a file without a `## Verdict` heading, accept without `--no-audit` refused without a journal or a status change.
- Failure in the middle and restart: checked by a probe. The fault tests at `tests/cli.rs:60594,60649,60706,60763` interrupt the save after replacing the decision. They check retry, recovery by a later registry write, one reason and note, and refusal without losing a later edit. `:60517,60543,14540` keep another stop and check removal failure, retry, and cruise going to the closer with a stale stop. These cover round-01 D3 and D4.
- Parallel work: checked by a probe. The competing answers are in `tests/cli.rs:60829,60975` and lead-1. `:60321` checks that a refusal for one issue does not recover another issue's journal. The linked-worktree fixture for direct accept at `:58824` advances `main` on a separate commit before accept and still closes.
- Repository: checked by a probe for submodules and nested checkouts in `tests/cli.rs:59990,59540`; the tests exercise the shared Git checks. `:59006` checks the refusal when code changed and the close after it is restored. The second fingerprint comparison is under the registry lock (`src/loop/accept.rs:916-961`), as required by round-01 D2. Renames are not used here, because same-round accept does not build a new file list. Long histories are not used here; the history boundary that matters after a reopen is checked in lead-2.
- System: checked by a probe on Linux with Git 2.43.0; the Git checks also ran with unusual paths (`tests/cli.rs:59497,60114`). Another OS, another Git version, long paths and case-folding file systems were not used here; those environments were not tested.
- Mutants: all eight were caught in a scratch copy. Removing the fresh stop choice, or not moving `claimed` to `review`, failed `loop_cruise_accepts_a_changes_needed_stop`. Dropping the reason, the skipped item names, or the no-round refusal failed `loop_accept_changes_needed_round_without_cruise`. Refusing an answer from another stop failed `loop_accept_changes_needed_leaves_other_answers_alone`. Not adding accept to old stops failed `loop_status_and_cruise_offer_accept_on_old_changes_needed_stop`. Applying an old answer after acceptance failed `loop_cruise_accept_wins_over_old_changes_needed_answer`. No mutants for text or gates; the failure, retry, and code-change cases use fault or file probes.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet` passed. Each full suite had 1020 passes, 1 ignored, and no failures. The full suites ran the named handoff tests.

## Not verified

I did not replay the developer's exact before-fix build. The round-02 audit records the old failures; the probes and mutants above check the round-03 code.
