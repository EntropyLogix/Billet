# Handoff: B197, round 03

## Summary

Fix the two round-02 decision items: list the gate role in the remaining role and stats texts, and check an accepted gate report in `blt-loop status ID` main only while the issue is in review.

## Changes

- `src/loop/session.rs`: the unknown role refusal now lists `gate` (`use design, arch, dev, audit, gate, or close`).
- `loop/roles/invoke-off.md`: the role list includes `gate`.
- `loop/README.md`: the Stats paragraph lists the gate among the record sources.
- `src/loop/status.rs`: `status ID` main runs the accepted gate report check only when `issue.status == "review"`.
- `tests/cli.rs`: updated the pinned role lists, added a `session one ID bogus` refusal test, added the claimed-state accepted gate report case after `blt rework`, and asserted the README Stats list.
- `tests/snapshots/loop/invoke/files/expected.json`: updated all invoke-off snapshot texts for `gate`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: unknown role refusal lists gate | `src/loop/session.rs:674`; `tests/cli.rs:17139` `session one ID bogus` refuses with `unknown role "bogus"; use design, arch, dev, audit, gate, or close`; `tests/cli.rs:16861` `session start ID lead` expects the same list. |
| D1: invoke-off role list and snapshots include gate | `loop/roles/invoke-off.md:7`; assertions at `tests/cli.rs:16956` and `tests/cli.rs:25172`; all 9 snapshot occurrences in `tests/snapshots/loop/invoke/files/expected.json` updated; prompt snapshot tests pass. |
| D1: README Stats paragraph lists gate | `loop/README.md:423`; assertion at `tests/cli.rs:10436`. |
| D2: status main checks accepted gate report only in review | `src/loop/status.rs:1410` guards `gate_accepted` with `issue.status == "review"`. |
| D2: claimed issue after rework with accepted last-round gate report | `tests/cli.rs:10106` `loop_gate_audit_and_status`: after `blt rework` (`claimed`, `rounds == 1`) with `review/round-01/audit-gate.md` verdict `accepted`, `blt-loop status ID` succeeds, starts `Issue: ID (claimed`, shows `report gate: accepted [by hand]`, and ends `Next: blt-loop dev ID`; `audit ID --gate` refuses `ID is claimed: complete the developer handoff before audit.` (`tests/cli.rs:10378`). The later review-state checks still refuse `status ID 1` for the old accepted report and `status ID` for the current round-02 accepted report. |
| Round-01 and round-02 contract behavior still holds | `loop_gate_audit_and_status` and the full suite pass. |
| Gate checks run in worktree | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` exit 0: 14 + 64 + 763 + 23 = 864 passed, 1 ignored. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed, 864 passed, 1 ignored.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b197
Branch: b197-pre-audit-gate-a-cheap-auditor-that-can-not-accept
Fingerprint: HEAD 2aa0e89bd0301ca1fcc51b82c1b3384abcf0f0f0 diff 4cf070a10d6a untracked e69de29bb2d1
