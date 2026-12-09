# Decision: B116, round 07

## Verdict

changes needed

## Changes

### D1 (P2) Do not block rebase for a path only in main's history

- Change: Check paths at risk from checking out the target and
  replaying the issue commits. Do not count a path just because an
  older main commit changed it. Keep the checks for paths Git can
  write, including paths moved during replay.
- Where: `loop/bin/loop:2193-2258,2314-2321`; closer conflict
  tests in `tests/cli.rs`.
- Done when: With a `code.txt` conflict, main adds `personal.cache`
  in one commit and removes it before the target. The first rebase
  shows the conflict and aborts with the local ignored bytes intact
  and no saved approval. The matching retry keeps the bytes and
  saves approval. A test with the add and remove on the issue
  branch instead refuses before losing the bytes. The existing
  tests for paths at risk and the README gates still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No change to the contract or scope was asked for or made. D1 keeps
the safe rebase and retry path from rounds 05 and 06.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`. No other auditor
  reports in this round.
- B116 contract, `handoff.md` and `round-06/decision.md`.
