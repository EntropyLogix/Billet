# Handoff: B38, round 02

## Summary

Shortened the developer and lead prompts in simple Basic English. Kept the
person's approval gate, changed-point list, required note, architect/designer
handoff, and `Next:` behavior. Added the full contract-change explanation to
`crew/README.md`.

## Changes

### D1 (P3) Shorten the role prompts

- `crew/roles/dev.md` and `crew/roles/lead.md` are shorter than the previous
  prompts and keep the contract rules for approval, contract updates, notes,
  handoffs, decisions, and `Next:` behavior.
- `tests/cli.rs` checks both prompt word limits and the required developer and
  lead instructions while keeping the review status-flow assertions.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:7219-7228` checks the developer prompt is under 350 words and the lead prompt is under 250 words. |
| D1 | `tests/cli.rs:7441-7456` checks the developer approval gate, note, revise, and status instructions. |
| D1 | `tests/cli.rs:7652-7668` checks the lead handoff, changed-point, approval-note, and accepted-verdict instructions. |
| D1 | `cargo fmt --check` passed. |
| D1 | `cargo clippy --all-targets --all-features -- -D warnings` passed. |
| D1 | `cargo test --all-targets --all-features` passed: 11 unit tests and 112 CLI tests. |

## Checks run

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-targets --all-features`

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet
Branch: main
Fingerprint: HEAD f49d7ff7518b14b4063d7342c23bedaa178f473e diff e9c762c64311 untracked 622f4c78e691
