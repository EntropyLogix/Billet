# Decision: B116, round 08

## Verdict

changes needed

## Changes

### D1 (P1) Keep ignored bytes when a gitlink is at risk

- Change: Include gitlink paths in the checkout, target, and replay
  path lists even when Git diff settings hide submodule changes.
  Keep the split between checkout, target, and replay paths.
- Where: `loop/bin/loop:2193-2210`; closer conflict tests in
  `tests/cli.rs`.
- Done when: A test sets `diff.ignoreSubmodules=all`, adds a
  gitlink at the target, and puts ignored local bytes at the same
  path. The first rebase and retry name the path and refuse before
  changing bytes, refs, HEAD reflog, or the index. Neither saves
  approval or a report. The main history case from round 07 D1
  still reaches its conflict and allows the matching retry.

### D2 (P2) Show the gitlink fix in the conflict report

- Change: Include gitlink commits in both patches used to make
  `conflict-fix.diff`, even when Git diff settings hide submodule
  changes.
- Where: `loop/bin/loop:2495-2497,2517-2531`; closer conflict
  tests in `tests/cli.rs`.
- Done when: A test resolves a gitlink conflict to a new commit,
  saves the gate pass, merges, and finishes with
  `diff.ignoreSubmodules=all`. The committed report names the
  path and shows the difference between the accepted and merged
  gitlink changes. The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No contract or scope change was asked for or made. D1 keeps the
path check from the last decision. D2 keeps the contract for the
record of what was merged.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`; `lead-2` accepted as
  `D2`. No other auditor reports in this round.
- B116 contract, `handoff.md` and `round-07/decision.md`.
