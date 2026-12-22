# Decision: B261, round 01

## Verdict

changes needed

## Changes

### D1 (P2) `place DIR` gets a fresh loop file lock after notes recovery (lead-2)

- Change: when notes recovery in `place` deletes the directory of the loop file lock, `place` takes the lock again and reads `loop.json` again before it writes. This applies to both recovery calls in `place`.
- Where: `src/loop/navigate.rs:1796`, `src/loop/navigate.rs:1849`; tests in `tests/cli.rs`.
- Done when: a new test kills `shared DIR` at `index.md` with a missing config directory, adds nothing, and runs `place DIR` with the same DIR. The first run exits 0, saves `dir` for the project in `loop.json`, makes the notes and leaves no journal. The test fails without the fix.

### D2 (P2) The retry works when recovery deleted the current directory (lead-4)

- Change: the retry does not depend on the current directory still being there. The same holds for the retry in `place` from D1.
- Where: `src/loop/navigate.rs:2544`, `src/loop/navigate.rs:2655`; tests in `tests/cli.rs`.
- Done when: a new test uses `XDG_CONFIG_HOME=PROJECT/cfg` (missing), kills `shared PROJECT/cfg/shared` at `index.md`, and runs the same command with the current directory `PROJECT/cfg/shared`. The run exits 0, saves `shared`, makes the notes and leaves no journal. The test fails without the fix.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 | Not in this issue: the defect also occurs without this change and is in lock code that all navigator commands use. Moved to B264. |
| lead-3 | Not in this issue: same reason as lead-1. Moved to B264. |

## Decided by the person

- `place DIR` is added to B261. This changes "Done when".
- lead-1 and lead-3 go to a separate issue: B264 (proposed).

## Sources

- `audit-lead.md` (lead-1 to lead-4). There are no other auditor reports.
