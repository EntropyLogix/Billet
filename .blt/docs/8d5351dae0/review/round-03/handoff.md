# Handoff: B276, round 03

## Summary

Added only the test requested by round-02 decision D1. No product code or role texts changed. The test keeps a role change away from a stopped non-`preparation` issue.

## Changes

- D1 (`tests/cli.rs:68168-68216`): Added `loop_engine_role_change_keeps_agents_off_other_stops`. An issue claimed by `dev` waits at the `auditors` stop of a cruise run. The test runs `navigate cruise ID --role dev=c` and asserts that the cruise output shows `stop: auditors; dev=c` without `Agents for ` lines, and that `status ID` shows `Stop: ID round 00: auditors` without `Agents for ` lines. Case group: a `--role` change while a non-`preparation` stop waits.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (role change while a non-`preparation` stop waits) | `tests/cli.rs:68168` `loop_engine_role_change_keeps_agents_off_other_stops`: `cargo test --locked --quiet --test cli loop_engine_role_change_keeps_agents_off_other_stops` passed (`1 passed; 0 failed`). |
| D1 test fails without the guard | With `if stop.kind != "preparation" { return Ok(None); }` removed from `src/loop/engine.rs:1956-1958`, `cargo test --test cli loop_engine_role_change_keeps_agents_off_other_stops -- --nocapture` failed (`exit 101`) at `tests/cli.rs:68208:5`. The cruise output included `Agents for designer: claude (m-a, low)` through `Agents for closer: claude (m-a, low)` for the `auditors` stop. With the guard restored the test passed. |
| Contract unchanged | Round-02 decision says D1 is only a test and changes no contract point. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: pass.
- `cargo test --locked --quiet`: pass on the second run (`cli`: `975 passed; 0 failed; 1 ignored`; `loop_prompts`: `23 passed; 0 failed`; status 0). The first full run had 3 failures (`loop_cruise_replays_unread_devin_limit_with_original_deadline`, `loop_cruise_retries_other_roles_over_own_in_progress_reports`, `loop_cruise_two_issues_different_developers_and_added_role`); each passed alone, and the second full run passed.
- `cargo +1.89 test --locked --quiet`: pass (`blt`: `14 passed; 0 failed`; `blt-loop`: `100 passed; 0 failed`; `cli`: `975 passed; 0 failed; 1 ignored`; `loop_prompts`: `23 passed; 0 failed`).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b276
Branch: b276-show-the-agents-of-every-role-at-the-preparation-stop
Fingerprint: HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 47778db65561 untracked e69de29bb2d1
Change: 729cca401ece1f6382a54bacef37bdd880dd7191
Change base: ea660dde884cfaf0928936036d6828aead0256d5
Change tree: b7ffe4044f5d416d470b0a46ad7b1431a8069395
