# Decision: B116, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Keep ignored local files on a refused retry

- Change: A retry with `--approve-conflict KEY` that fails to match
  must not lose or replace ignored local files. If trying the rebase
  would put those files at risk, refuse before changing them. Keep
  the matching retry path when there is no such risk. Do not save a
  yes or report for a refused retry.
- Where: `loop/bin/loop:2223-2225,2248-2254`; closer conflict tests in
  `tests/cli.rs`.
- Done when: A test gets a key for a `code.txt` conflict, then writes
  an ignored local file at a path tracked by the target and sets
  `merge.default=union`. The retry refuses without changing the
  file's bytes, the old branch tip, index, or worktree state. No
  approval or report is saved. The existing no-conflict rollback and
  matching-key tests still pass, as do the README gates.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No change to the contract or scope was asked for or made. D1 keeps
round 04 D1's rule that a refused retry leaves the files as before.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`. No other auditor
  reports this round.
- B116 contract, `handoff.md` and `round-04/decision.md`.
