# Audit: B251, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: `HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff 08f537884df8 untracked e69de29bb2d1`. `blt-loop fingerprint` gave the same result with no warning. I read the diff from this HEAD, including all seven changed files. There were no new files, contract notes, or earlier decisions to check.

## Findings

### lead-1 (P1) Accept on a review issue blocks registry writes

- Kind: normal use
- Where: `src/loop/accept.rs:534`, `src/store/review_write.rs:82,169`
- Problem: Same-round decision replacement is turned on only for `claimed` to `review`. On `review` to `review`, the journal cannot replace the decision it was made to save and stays pending. The test for direct accept only covers `claimed`.
- Reproduce: Submit a valid handoff. Write a `changes needed` decision but do not run `blt rework`. Run `blt-loop accept B1 --reason "Take the round as is"`. It exits 1 with `decision.md exists with different content`. The journal stays. An unrelated `blt add` also exits 1, and `blt-loop status B1` cannot read past the pending write.
- Expected: Direct accept on the last `changes needed` round works from `review` as well as `claimed`. The decision has the reason and skipped changes, the next step is the closer, and other registry writes still work.

### lead-2 (P1) Accept marks a stale handoff accepted

- Kind: normal use
- Where: `src/loop/accept.rs:534-544,895-913`
- Problem: The `changes needed` path skips the code check and the check under the write lock. Accept can save the old decision and send the issue to a closer that cannot take the code.
- Reproduce: Submit a handoff with its fingerprint, write a `changes needed` decision, and run `blt rework`. Edit a tracked file. Run `blt-loop accept B1 --reason "Take the reviewed round as is"`. It exits 0, marks the round `accepted`, and says `Next: blt-loop close B1`. Status says `WARNING: CHANGED since the handoff`; close exits 2 with `the code of B1 is not the code of the last handoff`.
- Expected: Accept that round only when the handoff code still matches. On a mismatch, leave the issue, decision and stop unchanged and say how to proceed.

### lead-3 (P1) Recovery loses a later edit to the decision

- Kind: forced failure
- Where: `src/store/review_write.rs:107-112,169-174`
- Problem: Recovery checks the live issue text but replaces any decision text that differs from the saved result. It has no copy of the original decision to tell it apart from a later edit.
- Reproduce: On a claimed `changes needed` round, use `tests/cli/loop_accept_fault.c` with `BLT_TEST_ACCEPT_FAIL_AT` set to the full `decision.md` path and `BLT_TEST_ACCEPT_EXIT=86`. Accept exits after it renames the decision but before it writes the issue. Add a line to `decision.md`. Run accept again. It reports `the acceptance of B1 is already saved`, removes the journal and loses the added line.
- Expected: Recovery may replace the original decision or keep the exact saved result. If the decision has other text, report the conflict and keep that text intact.

### lead-4 (P1) A saved acceptance can leave cruise at the old stop

- Kind: forced failure
- Where: `src/loop/accept.rs:778-798,958-963`, `src/loop/engine.rs:761-764`, `src/loop/engine/driver.rs:412-414`
- Problem: Stop removal depends on this accept process saving or recovering the journal. It ignores remove errors. Once the journal is gone, retry takes the normal accepted-round path and does not clear the stop.
- Reproduce: Use a claimed `changes needed` round with a matching round-01 stop. Stop accept after the decision rename with the same fault fixture as `lead-3`. Run `blt add` first; it recovers the acceptance. Retry accept: it exits 2 with `the code of B1 did not change after the acceptance of round-01`. Status still prints the old stop. The same stale stop remains if the stop directory is not writable during accept: accept exits 0; restoring write access and retrying does not clear the stop.
- Expected: Once acceptance is saved, resume must clear or ignore the matching old stop and go to the closer. It must not clear a different stop or add a second acceptance note. If a stop cannot be cleared and still blocks the loop, report that and give a retry that works.

## Verified claims

- Stop and resume: `tests/cli.rs:14356` and `:14471` check the accept, rework and stop commands. The latter checks navigator reason and both skipped changes, the move from `claimed` to `review`, and a close in the same cruise. The stop points to the decision for the list of changes.
- Direct accept: `tests/cli.rs:58755` checks the person reason, both skipped changes, the move back to `review`, `Next: blt-loop close`, and a real close. It also checks the exact refusal for a claimed issue with no round. `tests/cli.rs:58286` checks the open issue refusal and that refusals leave files unchanged.
- Gates: `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets -- -D warnings` passed. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` both passed (14, 80, 890 with 1 ignored, and 23 tests passed on the nonempty targets). The full runs include the named tests and the flow snapshot.
- Files: checked by a probe. A missing, unreadable, empty, or unrelated decision or handoff on a claimed round was refused without a journal or status change.
- Failure during a write: checked by a probe. A stop after the decision rename left the issue claimed with a journal; an immediate accept retry finished once and cleared the stop. The other recovery cases failed as in `lead-1`, `lead-3`, and `lead-4`.
- Parallel work: checked by a probe. Two accepts of the same round left one reason and one note; the other was refused. A commit on `main` for other work did not stop accept in a linked worktree. A write for another issue during recovery showed `lead-4`.
- Repository: checked by a probe. A linked worktree with a clean submodule and a committed file rename still matched the handoff and went to the closer step. A nested checkout and long Git history are not used here, because the new write acts on the named registry and last round; it does not walk Git history.
- System: checked by a probe on Linux with Git 2.43.0 and path lengths over 300 bytes. Another OS, Git version, and a case-insensitive file system were not used here, because they are not available in this checkout.
- Restart or stop: checked by a probe. A direct retry after an interrupted save gave one acceptance note and removed the stop. Recovery by another write before retry left the stop as in `lead-4`.
- Mutants in a copy: hide the accept command for a nonempty stop killed by `loop_cruise_accepts_a_changes_needed_stop` at `tests/cli.rs:14485`; record only the first skipped change killed by the same test at `:14520`; require a stop for accept killed by `loop_accept_changes_needed_round_without_cruise` at its command check; let a claim with no round pass the status check killed by its refusal check at `:58775`. No mutant for text or the gates, which are not product behavior. All probes left the worktree diff unchanged.

## Not verified

None beyond the system and repository cases noted above.
