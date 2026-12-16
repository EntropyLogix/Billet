# Decision: B119, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Keep the command running if the warning write fails

- Change: Accept lead-1. A write error in the older `blt` warning
  must not stop command dispatch. Keep the warning text on writable
  stderr and keep the command's own exit code and stdout.
- Where: `src/loop/version.rs:170-181`, `src/loop/main.rs:182-184`.
- Done when: With a `blt 1.4.3` stub first on PATH and stderr on
  `/dev/full`, `blt-loop flow` prints the same stdout and exits 0 as
  it does with writable stderr. The older, equal, and newer cases and
  the README gates still pass. Add a test for the failed warning write.

## Rejected points

None.

## Decided by the person

No contract change. No choice needed.

## Sources

- `blt show B119`
- `handoff.md`
- `audit-lead.md` (the only audit report for round 01)
