# Decision: B158, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Stop accept on a real read error for an LF path

- Change: In the checked fingerprint, check the full untracked Git path even if it has LF. Stop on a real Git error. Keep the legacy hash input, public stdout and exit code, one warning for the whole path, and the full path in the later handoff.
- Where: `src/loop/fingerprint.rs:149-175`; tests near `tests/cli.rs:41937` and `tests/cli.rs:42450`.
- Done when: With no saved tree, make `git hash-object` fail on the full untracked LF path. `accept --no-audit` exits 2, gives `Next:`, and writes no round, decision or note. A readable LF path still gives the old public fingerprint, one warning and one change line. `close` still takes the unchanged old handoff. The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None. | D1 takes `lead-1`. No extra reports. |

## Decided by the person

No new contract change. Keep A, B, the round 01 `lead-8` choice and the
move of the symlink target point to B169.

## Sources

- `blt show B158` (contract, hash `0945ba0863588d1a`).
- Round 05 `handoff.md` and `audit-lead.md`; round 04 D1 and round 02 D4.
- `status` showed only the round 05 lead report.
