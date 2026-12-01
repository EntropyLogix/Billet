# Handoff: B38, round 07

## Summary

Add three checks to `tests/cli.rs`. No product code changed in this round.

## Changes

- D1: Give the revise reason `the architect first: wrong form` its own issue with no ready notes. Check that `Next:` tells the person to approve it.
- D2: After an architect-first revise, add a `contract ready:` note by `dev`. Check that `Next:` still names the architect.
- D3: Check that the README tells the role to leave the description as it is and write the decision in its document if the person does not say yes.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `crew_roles_act_on_the_person_s_contract_decisions`, `tests/cli.rs:8235`. Matching `architect first:` anywhere in the reason gave `Next: blt-crew architect B2`; the test failed. |
| D2 | `crew_roles_act_on_the_person_s_contract_decisions`, `tests/cli.rs:8181-8182` (assertion at `:8144`). Accepting a ready note from any role gave the approval step; the test failed. |
| D3 | `crew_review_loop`, `tests/cli.rs:7347` (assertion at `:7355`). Removing the sentence gave `README contract rules lack`; the test failed. |

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --lib --test cli`: pass.
- `cargo +1.89 test --locked`: pass.
- `git diff --check main`: pass.
- In a test copy, `cargo test --test cli crew` passed all 54 tests before mutation. Each of the three mutations ran alone, failed at the listed assertion, and exited 101.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b38
Branch: b38-let-crew-roles-act-on-contract-decisions
Fingerprint: HEAD 3e0a77f947fc6c83727359aac275410a0dc51d2c diff f1b16e46161d untracked e69de29bb2d1
