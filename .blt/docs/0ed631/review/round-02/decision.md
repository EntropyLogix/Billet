# Decision: B27, round 02

## Verdict

accepted

## Changes

No changes. Both items of the round-01 decision are done (D1:
`crew/roles/common.md:7-8`; D2: `tests/cli.rs:6184-6227`, killing both
required mutants), all five contract points hold, and the README gates
pass in the linked worktree `/config/workspace/Billet-b27` (branch
`b27-crew-prompt-dedup`). Before integration, rebase on `main` (096f3fe
touches only `crew/README.md`, no overlap with B27).

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P3, prompt mutants M3, M5-M9 survive) | The person decided in round 01 (lead-2) that only contract point 1 needs a test, in the form of D2's literal-phrase check, and that the language rule, `SKILL.md` and reflow need none. Every survivor falls within that decision. |

## Decided by the person

- No new decisions in this round. The round-01 decision on lead-2 (tests
  required for contract point 1 only, as D2) still applies and is the
  reason lead-1 is rejected.

## Sources

- `.blt/docs/0ed631/review/round-02/audit-lead.md` (lead-1, rejected)
- No other auditor reports existed when this decision was written.
