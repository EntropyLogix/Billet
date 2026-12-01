# Handoff: B38, round 09

## Summary

Fixed D1 to D4. The contract did not change.

## Changes

- D1: Test the full first-role block in order. Remove weaker checks.
- D2: Test the full lead note. Remove weaker checks.
- D3: Test older, tied, and later ready notes for old revisions. The install guide says to update `blt` and the skill.
- D4: A blocked `dev` command now shows the same `Next:` as `status`. Keep the usual refusal when no role is pending.

## Evidence

All test lines refer to `crew_roles_act_on_the_person_s_contract_decisions`. Each mutant ran `cargo test --locked --test cli crew` and failed at the named check (exit 101).

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:8158`; M19 swaps `unclaim` and `revise`. |
| D2 | `tests/cli.rs:8364`; M17 replaces `<one line>` with `<a full transcript>`. |
| D3 | `tests/cli.rs:8309`; M18 accepts a tie and fails on the tied note. The same-second tests with a count pass (`tests/cli.rs:8274,8287`). See `crew/README.md:247`. |
| D4 | `tests/cli.rs:8128-8130` checks exit 2, the same `Next:`, and no approval hint for both roles (`:8172,8207`). `:8222` checks the usual refusal. |

## Checks run

- `cargo test --locked --test cli crew`: 54 passed.
- `cargo fmt --all -- --check`: passed.
- `cargo test --locked --lib --test cli`: 134 passed.
- `cargo +1.89 test --locked`: 134 passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `git diff --check`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b38
Branch: b38-let-crew-roles-act-on-contract-decisions
Fingerprint: HEAD 3e0a77f947fc6c83727359aac275410a0dc51d2c diff 28d5883330f8 untracked e69de29bb2d1
