# Decision: B34, round 07

## Verdict

accepted

## Changes

None. All items D1–D7 of the round-06 decision are done, the gates pass,
and every contract point (1–8) has at least one mutant that the tests
kill. No new problem was found.

## Rejected points

| Point | Reason |
| --- | --- |
| Mutant: `{{BASE}}` in closer-branch.md step 3 rendered as `HEAD0` survives | Equivalent for contract point 3: it can only make the closer run the gates when the base did not move (safe direction); the mutant that stops the gates after a moved base (`{{BASE}}` as the main tip) is killed. No change. |
| Some new lines in crew/README.md are longer than 76 characters | `main` already has 13 such lines and no repository rule asks for a width. No change. |

## Decided by the person

Nothing was put to the person in this round: no point changes the
contract or the scope.

No other auditor report existed when the lead decided (`blt-crew status
B34` listed only the lead's report).

## Sources

- .blt/docs/6433a1/review/round-07/audit-lead.md (mutants for D1–D7 and
  contract points 1–8, probe of a deleted file in main mode)
- .blt/docs/6433a1/review/round-07/handoff.md
- .blt/docs/6433a1/review/round-06/decision.md
- `blt show B34` (contract points 1–8)
- AGENTS.md
