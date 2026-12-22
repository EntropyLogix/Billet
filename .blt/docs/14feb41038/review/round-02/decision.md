# Decision: B264, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Test each retry guard the contract needs, or remove it

- Change: from lead-1. For each guard below, add a test that fails when the
  guard is removed, or remove the guard and show in the handoff why that
  path cannot be stale:
  - the `Err(error) if error.stale => return Ok(Setup::Retry)` arms in
    `shared` and `place` (no exit-2 lock error, contract point 3);
  - `lock.current_dir(&again)` in `Scope::open` after the lock is acquired
    (a directory replaced while the run waits for the lock; the generic
    path at `navigate.rs:2794` has no later check);
  - the check of `settings` and `source` at the start of `place_notes`
    (no alias of a stale held lock, contract point 4);
  - the `failure.stale` arm in `recover_loop` (retry, not a recovery
    error).
- Where: `src/loop/navigate.rs:1712`, `1834`, `1894`;
  `src/loop/navigate/batch.rs:443-446`, `566`, `812`; tests in
  `src/loop/navigate/batch.rs` or `tests/cli.rs` (the Linux GNU fault
  helper may get one more pause point, test-only).
- Done when: mutants M18, M21, M14a and M5c from `audit-lead.md` each make
  a named test fail, or the guard is gone and the handoff gives the
  reason; the handoff lists the test per guard; all gates pass.

### D2 (P3) Keep one stale check per boundary

- Change: from lead-2. Remove the checks that repeat a check next to them
  on the same path, or give each a test that fails without it:
  - the start checks of `write_loop_setting` and
    `write_loop_setting_pinned` (the check before the rename stays);
  - the second check in `place_notes`, after the scope is made;
  - the held check after `DirLock::acquire` in `open`;
  - `|| !notes.current_dir()` in `recover_referenced`;
  - the two checks in `load_nav` around the `loop.json` read.
- Where: `src/loop/navigate.rs:1613`, `1622`, `2619`, `2624`;
  `src/loop/navigate/batch.rs:463-466`, `553`, `828`.
- Done when: mutants M4c+M4d, M14b, M15b, M5b1 and M16+M16b from
  `audit-lead.md` are caught by a test, or those checks are gone; the
  D1 tests and the existing tests still pass; all gates pass.

### D3 (P3) Test the retry when a file replaces the selected directory

- Change: from lead-3. Add a test where the selected directory is
  replaced by a file during acquisition and the run retries and exits 0;
  or remove the `NotADirectory` handling and give the reason in the
  handoff.
- Where: `src/loop/navigate/batch.rs:284`, `559`.
- Done when: mutants M19 and M20 from `audit-lead.md` are caught by a
  test, or the handoff gives the reason.

## Rejected points

| Point | Reason |
| --- | --- |
| `loop_cruise_retries_other_roles_over_own_in_progress_reports` failed once | Only under load from my parallel mutant builds; it passed 3 of 3 alone and in a second full run. It does not use the changed paths. |
| M22 (`|| !scope.current_dir()` after `recover_notes` in `shared`) | Not caught alone, but round 01 showed the pair with `settings_stale()` is caught together; one of the two is enough for the regression. No change. |
| Native macOS and Windows runs of round 02 | Not a change for the developer. Round 01 passed natively; Adam or the navigator runs `billet-mac` and `billet-win` before the merge. |
| Rebase on the new `main` (release 1.5.6) | Not part of this round; it happens at integration. |

## Decided by the person

No person in this session. No contract change is proposed; D1, D2 and D3
are inside the current contract.

## Sources

- `.blt/docs/14feb41038/review/round-02/audit-lead.md` (lead; the only report
  in this round, finished).
