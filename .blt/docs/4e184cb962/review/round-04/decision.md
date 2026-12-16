# Decision: B158, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Keep public fingerprints stable

- Change: Keep the public `fingerprint` stdout and exit code from before B158, also for untracked paths with LF. Do not treat an unchanged handoff from the old version as changed code. Keep one warning for the full path and keep `accept` able to list that path as one change.
- Where: `src/loop/fingerprint.rs:132-175`, `tests/cli.rs:41894-41932`.
- Done when: Compare `fingerprint` stdout and exit code with the old version for an untracked file with LF in its name. The warning names the full path on one line. With the old fingerprint in an accepted handoff, `close` lets the closer continue without a new round. A later `accept` can still list such a path once. The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None. | `lead-1` needs a change. No extra reports. |

## Decided by the person

No new contract change. Keep point B, the round 01 `lead-8` choice and the move of the symlink target point to B169.

## Sources

- `blt show B158` (contract, hash `7e4a7686a21cfebc`).
- Round 04 `handoff.md` and `audit-lead.md`; round 03 `decision.md`.
- `status` showed only the round 04 lead report. D1 takes `lead-1`.
