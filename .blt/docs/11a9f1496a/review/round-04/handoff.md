# Handoff: B197, round 04

## Summary

Fix the round-03 decision item: `blt-loop status ID ROUND` checks an accepted gate report only when the issue is in review, as status main and the other commands do.

## Changes

- `src/loop/status.rs`: the accepted gate report check in the `status ID ROUND` path runs only when `issue.status == "review"`.
- `tests/cli.rs`: in `loop_gate_audit_and_status`, after `blt rework` and with a `claimed` issue (`rounds == 1`) whose round-01 gate report has verdict `accepted`, `blt-loop status ID 1` succeeds and shows the accepted gate report.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: `status ID ROUND` checks accepted gate report only in review | `src/loop/status.rs:1402` guards `gate_accepted(&issue, numeric)` with `issue.status == "review"`. |
| D1: claimed issue with accepted round-01 gate report and `rounds == 1` | `tests/cli.rs:10106` `loop_gate_audit_and_status`: after `blt rework`, `review/round-01/audit-gate.md` is set to `accepted`; at `tests/cli.rs:10379` `blt-loop status ID 1` succeeds and contains `report gate: .blt/docs/.../review/round-01/audit-gate.md\n    accepted\n`. `blt-loop status ID` also succeeds and `audit ID --gate` still refuses `ID is claimed: complete the developer handoff before audit.` |
| D1: review-state refusal tests still pass | `tests/cli.rs:10278` refuses `status ID`, `status ID 1`, `audit ID`, `audit ID --extra`, `accept ID --reason x`, `close ID` on a review-state accepted gate report with `Next: blt-loop audit ID --gate (the gate repairs ...)`; the old-round and new-round review-state checks at `tests/cli.rs:10400` and `tests/cli.rs:10425` still refuse. Test run: `cargo test --locked --quiet loop_gate_audit_and_status` passed. |
| Gate checks run in worktree | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0: 14 + 64 + 763 + 23 = 864 passed, 1 ignored. `cargo +1.89 test --locked --quiet` exit 0: 763 + 23 passed, 1 ignored. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed, 864 passed, 1 ignored.
- `cargo +1.89 test --locked --quiet`: passed, 786 passed, 1 ignored.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b197
Branch: b197-pre-audit-gate-a-cheap-auditor-that-can-not-accept
Fingerprint: HEAD 2aa0e89bd0301ca1fcc51b82c1b3384abcf0f0f0 diff 08b209505cbe untracked e69de29bb2d1
Change: 42e3c9e0e364f9f855a4a8cc81c5ecafb619d703
Change base: 2aa0e89bd0301ca1fcc51b82c1b3384abcf0f0f0
Change tree: 2f0b0349a2dae15fdd6882cec5dfd0b923f2e4bd
