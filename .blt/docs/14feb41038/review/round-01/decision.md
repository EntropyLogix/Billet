# Decision: B264, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Give each stale-state guard a test, or remove it

- Change: from lead-1. For each guard below, add a test that fails when the
  guard is removed, or remove the guard and show in the handoff why that
  path cannot be stale:
  - the checks in `write_loop_setting_pinned` after the pin and before the
    rename (navigator note 2: `talk`, `shared --no`, last `shared` write);
  - `Setup::Retry` on a stale scope in `recover_loop` and
    `recover_referenced`;
  - the two stale returns in `replay` (held loop-file scope stale, and
    `referenced` failing with `stale`).
- Where: `src/loop/navigate.rs:1622`, `src/loop/navigate.rs:1667`,
  `src/loop/navigate/batch.rs:800-833`, `src/loop/navigate/batch.rs:1280-1295`;
  tests in `tests/cli.rs` (the Linux GNU fault helper may get one more pause
  point, test-only).
- Done when: mutants M4a, M4b, M5, M8 and M9 from `audit-lead.md` each make a
  named test fail, or the guard is gone and the handoff gives the reason; the
  handoff lists the test per guard.

### D2 (P3) Remove duplicate stale checks

- Change: from lead-2. Keep one check per boundary. Remove the checks in
  `alias` that repeat the checks of its callers, and the extra
  `settings_stale()` checks that no test needs, or give each a test that
  fails without it.
- Where: `src/loop/navigate/batch.rs:488-498`; `src/loop/navigate.rs:1703`,
  `1727`, `1831`, `1930`.
- Done when: mutants M3 and M13 from `audit-lead.md` are caught by a test, or
  those checks are gone; all gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Native macOS and Windows runs | Not a change for the developer: no local macOS or Windows machine. CI on three OSes checks it after a push, which needs Adam. Adam decides before the merge (navigator note). |
| `recover_notes(None)` leaves a journal when the notes scope itself is stale (`batch.rs:1294`) | Not verified and outside the contract. Following the navigator note ("rare cases outside the contract go to one proposal"), the navigator may add one proposal for it; the lead role adds no issues. |

## Decided by the person

No person in this session. No contract change is proposed; D1 and D2 are
inside the current contract.

## Sources

- `.blt/docs/14feb41038/review/round-01/audit-lead.md` (lead; the only report
  in this round, finished).
