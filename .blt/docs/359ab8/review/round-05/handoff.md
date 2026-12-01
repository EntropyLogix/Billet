# Handoff: B38, round 05

## Summary

The developer and the lead may change the contract after the person says yes in the session. The developer sends an issue to the architect or the designer first, and `blt-crew status` names that role. Round 05 finishes the work after B35 and B41 were merged to `main`.

## Changes

- `crew/roles/dev.md`: the contract-change rule keeps the other points and the history. The architect or designer first rule runs `blt unclaim`, `blt revise --reason "<role> first: ..."`, `blt note` and `blt-crew status` in order, and stops on a failed command. The large-work rule asks if the architect goes first. The text is 349 words, under the 350 limit (it was 360 on `main` after B35).
- `crew/roles/lead.md`: no change against `main`. It already has the contract-change rule (point 5), the changed points in the decision (point 4) and the `--by lead` note. The round 04 shortening was dropped: it removed rules outside B38.
- `crew/roles/common.md`: the people-only commands now say that the role text names the only exceptions.
- `crew/bin/crew`: `first_role` makes `Next:` of a proposed issue name the architect or designer after a `revised: architect first:` or `designer first:` entry, until that role leaves its ready note at or after the revise.
- `crew/README.md`: the contract-change and architect-first paragraphs match the role texts and say the next round audits the description as it is then.
- `tests/cli.rs`: new test `crew_roles_act_on_the_person_s_contract_decisions`; `crew_review_loop` checks the new dev rules; `crew_status_names_the_agent_of_each_document` checks the supervisor rule as prose, after its rewording in the B35 rebase.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 | `crew/roles/dev.md:15-20`, `crew/roles/lead.md:15-20`; `tests/cli.rs:7601-7628`, `tests/cli.rs:8222-8232` and the lead checks in `crew_review_loop` |
| 2 | "show the exact replacement text for every changed point", "only after the person says yes", "Without yes, do not update": `tests/cli.rs:7601-7616` (dev), lead checks after `tests/cli.rs:7824` |
| 3 | `blt note {id} --by dev "contract changed with the person's approval: <one line>"`: `tests/cli.rs:7617-7622`; `--by lead`: lead checks in `crew_review_loop` |
| 4 | "Change only those points; keep the other points and the history": `tests/cli.rs:7606-7607` |
| 5 | Lead "Name every contract point changed by the person's decision" and README "A lead's decision names every changed contract point": `tests/cli.rs:7343-7356`, `tests/cli.rs:8222-8232` |
| 6 | `crew_roles_act_on_the_person_s_contract_decisions` (`tests/cli.rs:8114`): unclaim, revise, note, then `Next:` names the architect (`:8161`, `:8167`) or designer until its ready note; a reason without the prefix gives `blt approve` (`:8212`) |
| 7 | Word limits: `tests/cli.rs:7320-7330`; README rules: `tests/cli.rs:7342-7356` |

## Checks run

- `cargo fmt --check` passed.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- `cargo test --all-targets --all-features` passed: 123 + 11 tests, 0 failures.
- `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD 3e0a77f947fc6c83727359aac275410a0dc51d2c diff 1c6291ed626e untracked e69de29bb2d1
