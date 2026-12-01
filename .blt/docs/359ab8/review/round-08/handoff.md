# Handoff: B38, round 08

## Summary

Fixed D1 to D5 from round 07 in the B38 worktree.

## Changes

- D1: A role-first revise saves the note count. Only a ready note from the chosen role after that count ends the wait. For old entries with no count, a later timestamp is required.
- D2: Crew reads the last revise even when its reason spans more than one line. An ordinary multiline reason returns to approval.
- D3: The tests check the full `blt update ID --body -` command for the developer and lead.
- D4: The test rejects a designer-first reason with text before the prefix.
- D5: The test checks that the person, not the developer, chooses which role goes first.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `crew_roles_act_on_the_person_s_contract_decisions`, `tests/cli.rs:8272` and `:8285`: holds and clears `Next:` for both roles using fixed equal timestamps. |
| D2 | Same test, `tests/cli.rs:8309`: normal approval after an ordinary two-line revise that follows an architect-first revise. |
| D3 | Same test, `tests/cli.rs:8160` and `:8333`: both rendered commands include the issue ID and end with `--body -`. M10 and M11 each fail at their own assertion with exit 101. |
| D4 | Same test, `tests/cli.rs:8318`: normal approval for `the designer first: wrong form`. M12 fails there with exit 101. |
| D5 | Same test, `tests/cli.rs:8154-8163`: the person's choice starts the steps. M13 fails there with exit 101. |

## Checks run

- `cargo fmt --all -- --check`, `sh -n crew/bin/crew`, and `git diff --check`: passed.
- `cargo test --locked --test cli crew`: 54 passed, including after the final command assertion edit.
- `cargo test --locked --lib --test cli` and `cargo +1.89 test --locked`: 11 library tests and 123 CLI tests passed in each run.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- M10 to M13: each ran `cargo test --locked --test cli crew` on its own in a test copy. All failed at the expected assertion. No mutant remains.
- Tests use the default temp directory. A `TMPDIR` inside the linked worktree makes three test fixture registries fail to init.

## Disputed

None.

## Unrelated problems recorded

None in this round.

Worktree: /config/workspace/Billet-b38
Branch: b38-let-crew-roles-act-on-contract-decisions
Fingerprint: HEAD 3e0a77f947fc6c83727359aac275410a0dc51d2c diff 50b0651792fb untracked e69de29bb2d1
