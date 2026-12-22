# Decision: B249, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Keep timed limits timed after replay

- Change: Keep an expired deadline distinct from a limit that had no reset. Do not turn a timed limit from a completed log into a round-long block when it is first read late (`lead-1`).
- Where: `src/loop/usage.rs:929-951`, `src/loop/engine/driver.rs:944-948,2005-2029`, and the CLI replay tests.
- Done when: Stop with a completed but unread Devin session. Resume before the `14:16 UTC` deadline and keep the same wait. Resume at or after `14:16 UTC` and let the only entry run, without `no agent left` or a new wait. A limit with no stated reset still skips that entry for the round.

### D2 (P1) Keep the reset time stated in the real Devin log

- Change: Read the stated UTC reset when it is present with a relative wait in this Devin form. Do not release the entry earlier than the stated reset (`lead-2`).
- Where: `src/loop/usage.rs:185-238,740-757`, the Devin engine tests, and catalog `D1`.
- Done when: The source log in `lead-2` starts the next entry and saves `1797776460` at `2026-12-20T14:19:26Z`, not `1797776399`. Duration-only and clock-only cases still keep the stated wait or reset.

### D3 (P1) Keep a failed quota check on the failure path

- Change: Do not read the name of a failed check as a statement that a quota was hit (`lead-3`).
- Where: `src/loop/usage.rs:1062-1086,1292-1307`, `tests/cli.rs:15341-15470`.
- Done when: `Error: Quota exceeded check failed: permission denied.` with exit 1 ends as `failed` without starting the next agent. The real quota forms still start the next entry.

### D4 (P1) Keep an unread limit when saving its mark fails

- Change: Do not mark a limit session done before its limit mark is saved (`lead-4`).
- Where: `src/loop/engine/driver.rs:925-949` and a CLI test for this limit path.
- Done when: A write failure on `engine.loop-tmp` leaves the completed AGY session ready to be read. Remove the blocker and resume: save the original deadline once and start the next entry. This does not call for changes to other engine writes.

### D5 (P2) Give each catalog form a source that can be checked

- Change: Fix the `C1` paths and say whether they are all sources or examples. Link `O1` to the sources that show its type, reset field and JSON log shape. Keep only the sourced Pi form in `P1`; label the existing cases as regression fixtures (`lead-5`).
- Where: B249's message catalog and the catalog evidence in the next handoff.
- Done when: The paths open the source logs listed for `C1`, the links support `O1` and `P1`, and each listed form has an engine test for the next entry and its reset, if present. All README gates pass.

## Rejected points

None in this round. The old forms, date formats and zones moved to `B253` stay out of scope.

## Decided by the person

No change to the contract. The existing scope agreed with Adam applies: local forms and at most one documented form per agent with no local form. The changes above apply its limit, reset, plain failure and source requirements.

## Sources

- `blt show B249`, `blt show B253`, and round-03 `decision.md`
- Round-04 `handoff.md` and `audit-lead.md` (`lead-1` to `lead-5`)
- `blt-loop status B249`: no other round-04 audit reports
