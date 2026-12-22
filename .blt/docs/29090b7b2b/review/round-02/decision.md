# Decision: B251, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Let only one answer take a changes needed stop

- Change: Refuse accept before saving if `rework` or `stop` is already queued for the same stop. Give a next step that lets cruise apply the queued answer. Make accept and answer agree on which one wins so an answer for that stop cannot run after accept succeeds. Leave answers for other stops alone.
- Where: `src/loop/accept.rs:889-913,973-1002`, `src/loop/answer.rs:291-311`, `src/loop/engine/driver.rs:611-617,660-742`
- Done when: Tests pause after saving each of `rework` and `stop` but before the driver uses it. Accept refuses and leaves the issue, decision and queued answer unchanged. The driver uses the queued answer. If accept wins, cruise closes the accepted round without a new dev round or a stopped issue. Keep the tests for both callers and for retry after a failed save.

### D2 (P2) Offer accept on an already saved stop

- Change: Show `accept ID --reason TEXT` with the existing `rework` and `stop` choices on every active `changes needed` stop, including stops saved before the update. Do not add the choice to another stop or show it twice.
- Where: `src/loop/engine.rs:725-742,1075-1144`, `src/loop/status.rs:1267-1274`
- Done when: A test loads a stop in the old format with only `rework` and `stop`. Status shows all three choices in `Answer:` and `Next:`, and cruise offers accept when it shows that stop. Accept still saves the reason and changes not done and closes that round.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both lead findings need changes. |

## Decided by the person

No contract or scope change is needed.

- Keep the three stop choices and the same permission for the person or navigator. Show the choices on stops already saved.
- Keep the reason and changes not done in the same decision. Keep earlier scope decisions.
- End the dev claim and go to the closer after accept. Do not apply a conflicting answer to the same stop.
- Keep direct accept outside cruise, the no-round refusal, the handoff code checks, and the full test gates.

## Sources

`audit-lead.md` was the only report used: `lead-1` to D1 and `lead-2` to D2. No other reports were present or in progress. The four fixes from round 01 were verified on their named paths.
