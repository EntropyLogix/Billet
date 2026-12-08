# Decision: B131, round 05

## Verdict

changes needed

## Changes

### D1 (P2) Keep audit-only mode in all retry commands

- Change: Keep `--audit-only` in `Next:` when a stop tells the person to
  run `receive` with a corrected number or pull request. Keep the
  separate take command after acceptance.
- Where: `loop/bin/loop:3618-3620,4120-4137,6039-6053` (lead-1).
- Done when: Tests show that a bad number, a closed pull request, a
  wrong target repository or base branch, and a head that is not from
  a fork keep `--audit-only` in the retry command. A plain take still
  gives a plain take retry. An audit-only acceptance still gives a
  separate command to take the pull request.

## Rejected points

| Point | Reason |
| --- | --- |
| None | The lead finding needs a change. |

## Decided by the person

No new decision. Keep all contract points and scope as they are.

## Sources

- B131 contract, round 05 `handoff.md`, and round 04 `decision.md`.
- Round 05 `audit-lead.md` (lead-1).
- `blt-loop status B131` showed no other auditor reports for round 05.
