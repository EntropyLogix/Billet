# Handoff: B40, round 01

## Summary

The lead audit refusal now explains the open and claimed states in simple terms and keeps the developer handoff as the next step.

## Changes

- `role_lead` gives separate refusals for open and claimed issues, with a short fallback for other non-review states. Evidence: `crew_review_loop` in `tests/cli.rs:7195-7200` and `tests/cli.rs:7432-7438`.
- The regression test checks both refusal messages and their recovery command. Evidence: `cargo test --test cli crew_review_loop -- --exact` — passed.
- The review state machine is unchanged. Evidence: `cargo test --all-targets --all-features` — 123 passed, 0 failed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Status-specific lead refusals | `crew_review_loop` in `tests/cli.rs:7195-7200` and `tests/cli.rs:7432-7438` — passed |
| Review flow regression coverage | `cargo test --all-targets --all-features` — 123 passed, 0 failed |

## Checks run

- `cargo fmt --check`
- `sh -n crew/bin/crew`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --test cli crew_review_loop -- --exact`
- `cargo test --all-targets --all-features`

## Disputed

## Unrelated problems recorded

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD f49d7ff7518b14b4063d7342c23bedaa178f473e diff 9dec10bf5dd9 untracked 622f4c78e691
