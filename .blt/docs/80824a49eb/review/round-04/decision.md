# Decision: B109, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Keep a GitHub SSH alias working for fork push

- Change: Accept `lead-1`. In round 03 D2's push check, use the GitHub
  service that the configured Git SSH transport reaches, not just the
  name in the URL. Do not allow a push to another service.
- Where: `src/loop/sync/contribute.rs:381-405`, `src/loop/remote.rs:69-79`,
  and the offline tests for separate fetch and push URLs.
- Done when: With GitHub HTTPS fetch URLs and an SSH push alias for
  `ssh.github.com:443`, an offline test pushes the branch and opens the
  stub PR on `github.com` with the right fork owner. Keep the direct
  GitHub and Enterprise tests and the cross-service refusal tests.

## Rejected points

| Point | Reason |
| --- | --- |
| `lead-2`: failed Git push URL read | Proposal only. This needed a forced Git failure; do not add it to the last-round repair. |
| Bracketed IP advice in `receive` | The round 03 proposal stays out of this repair. |

## Decided by the person

The navigator asked for changes only for D1 or D2 of round 03, a
broken gate, or a break in normal use on GitHub or Enterprise. The
SSH alias case breaks D2 on `github.com`. The direct port 443 case
and the gates pass. No contract text changes: the repair follows
contract points 1 and 2, and the offline test requirement.

## Sources

- `blt show B109`
- `handoff.md`
- `../round-03/decision.md`
- `audit-lead.md` (the only auditor report for this round)
