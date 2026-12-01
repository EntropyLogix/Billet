# Decision: B38, round 06

## Verdict

changes needed

## Changes

### D1 (P2) Test that a revise reason must start with "architect first:" or "designer first:"

- Change: The test step with `blt revise ID --reason "the architect first: wrong form"` now passes by chance: an architect note "contract ready: again" from the same second counts as done, so the approve line comes even if crew matches "architect first:" anywhere in the reason. Add a case where such a reason (not at the start) comes on an issue with no architect ready note at or after that revise (for example a new issue, or old note timestamps as in the designer step), and assert that `Next:` is the approve line, not `blt-crew architect ID`.
- Where: `tests/cli.rs`, `crew_roles_act_on_the_person_s_contract_decisions` (near `:8227-8231`). Product code `crew/bin/crew:253-256` should not need a change.
- Done when: the mutant that changes `'architect first:'*)` to `*'architect first:'*)` in `crew/bin/crew` fails `cargo test --test cli crew`.

### D2 (P3) Test that only the chosen role's ready note ends the "first" step

- Change: Add a case where, after an architect-first revise, another role (for example `--by dev` or `--by designer`) leaves a note that starts with `contract ready:`, and assert that `Next:` still names `blt-crew architect ID`.
- Where: `tests/cli.rs`, `crew_roles_act_on_the_person_s_contract_decisions`.
- Done when: the mutant that changes `grep "^- [^ ]* [^ ]* UTC $role: $ready"` to `grep "UTC [a-z]*: $ready"` in `crew/bin/crew:258` fails `cargo test --test cli crew`.

### D3 (P3) Test the README "without that yes" sentence

- Change: Add to the README checks the sentence "Without that yes, the description stays as it is and the decision goes into the handoff or `decision.md`" (contract point 2, second sentence, in the README as point 7 asks).
- Where: `tests/cli.rs:7342-7356`.
- Done when: the mutant that deletes that sentence from `crew/README.md:304-305` fails `cargo test --test cli crew`.

## Rejected points

| Point | Reason |
| --- | --- |
| Same-second ready note (lead report, "Not verified") | Not reproduced in normal use; not a change for this round. |

## Decided by the person

No points went to the person: all three changes add tests inside the current contract. No contract point was changed; the contract in `blt show B38` stays as it is.

## Sources

- Contract: `cd /config/workspace/Billet && blt show B38`.
- `.blt/docs/359ab8/review/round-06/handoff.md`.
- `.blt/docs/359ab8/review/round-05/decision.md`: D1 to D5 checked and done.
- `.blt/docs/359ab8/review/round-06/audit-lead.md` (lead-1 to lead-3, 33 mutants, probes). No other auditor reports in this round.
- Gates run by the lead in `/config/workspace/Billet-b38`: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets --all-features`, `git diff --check main` (all exit 0).
