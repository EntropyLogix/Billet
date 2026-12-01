# Handoff: B38, round 01

## Summary
Implemented the approved developer and lead behavior for contract decisions made by the person in the same session.

## Changes

- Contract changes by the developer are allowed only after showing the changed text, receiving the person's approval, updating only those points, and recording a note. Evidence: `crew_roles_act_on_the_person_s_contract_decisions` in `tests/cli.rs:7857-7866` checks the developer instructions.
- The developer can hand an issue to the architect or designer after the person's decision by unclaiming, revising, and recording a note. Evidence: `crew_roles_act_on_the_person_s_contract_decisions` in `tests/cli.rs:7867-7871` checks the instructions, and `tests/cli.rs:7874-7894` exercises the architect-first status flow.
- `blt-crew status` names the requested architect or designer until the corresponding ready note occurs, then returns to approval. Evidence: `crew_roles_act_on_the_person_s_contract_decisions` in `tests/cli.rs:7883-7894` and `tests/cli.rs:7912-7926`.
- The lead instructions permit the same approved contract update and require the changed points in the decision document. Evidence: `crew_roles_act_on_the_person_s_contract_decisions` in `tests/cli.rs:7938-7957`.
- Shared role instructions document that role-named registry commands are exceptions to the people-only rule. Evidence: `crew_roles_act_on_the_person_s_contract_decisions` in `tests/cli.rs:7848-7852`.
- The workflow README documents the contract-decision rules and the developer handoff path. Evidence: `crew/README.md` and the full test suite.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract decision behavior | `cargo test --all-targets --all-features` — 113 passed, 0 failed |
| Formatting | `cargo fmt --check` — passed |
| Linting | `cargo clippy --all-targets --all-features -- -D warnings` — passed |
| Full implementation regression | `crew_roles_act_on_the_person_s_contract_decisions` in `tests/cli.rs:7827` — passed |

## Checks run

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-targets --all-features`

## Disputed

## Unrelated problems recorded

B40 tracks the inaccurate refusal and recovery hint when `blt-crew audit` is run while an issue is `claimed` or `open`.

Worktree: /config/workspace/Billet-b38
Branch: b38-let-crew-roles-act-on-contract-decisions
Fingerprint: HEAD f49d7ff7518b14b4063d7342c23bedaa178f473e diff e83653c155cd untracked e69de29bb2d1
