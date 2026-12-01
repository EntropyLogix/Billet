# Decision: B38, round 09

## Verdict

changes needed

## Changes

### D1 (P2) Test that both roles show the new text before an update

- Change: In each rendered prompt, test the approval steps in order: show the exact replacement text for every changed point; run `blt update ID --body -` only after the person says yes to that text. Replace the separate assertions for the steps this check covers. Keep both prompts and the contract unchanged.
- Where: `tests/cli.rs`, in `crew_review_loop` and `crew_roles_act_on_the_person_s_contract_decisions`. The steps come from `crew/roles/dev.md:15-20` and `crew/roles/lead.md:16-20`.
- Done when: `cargo test --locked --test cli crew` passes with the current prompts. It fails at the order check when either prompt is changed on its own to put `blt update` and its yes rule before showing the exact text (M10 for the developer, M13 for the lead).

## Rejected points

| Point | Reason |
| --- | --- |
| None | The four fixes from round 08 pass. There were no extra reports. |

## Decided by the person

No contract or scope change. The contract in `blt show B38` stays as it is.

## Sources

- `blt show B38`, round 09 `handoff.md`, and round 08 `decision.md`.
- Round 09 `audit-lead.md`: `lead-1`, both surviving mutants, and the passing checks.
- `blt-crew status B38`: only the lead report in round 09.
