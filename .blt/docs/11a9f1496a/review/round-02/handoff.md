# Handoff: B197, round 02

## Summary

Fix the three round-01 decision items: stop work and cruise on a current accepted gate report without a gate key, check only the current round for an accepted gate report in status main, and add the `--gate` and `gate` forms for `session one` and `session start` with docs and tests.

## Changes

- `src/loop/engine/driver.rs`: `gate_refused_stop` helper; `decide_and_act` stops any review issue with a current accepted gate report; `start_named_role` refuses any non-gate role in that state; gate accepted session uses the same stop.
- `src/loop/status.rs`: status main checks only the current round for an accepted gate report.
- `src/loop/session.rs`: `session one ID audit --gate`, `session start ID audit --gate` and `ROLE` `gate`; gate role checks refuse a non-review issue and a round with another audit report as `audit ID --gate` does; missing gate profile entry refuses with a config Next.
- `src/loop/text.rs`: usage lists both `session start ID audit --gate` and `session one ID audit --gate`; role list includes `gate`.
- `loop/roles/invoke.md`, `loop/README.md`: document the gate session form and `gate` role.
- `tests/cli.rs`: decision cases in the gate and session contract tests; usage form list and spelling checks; usage snapshot updated.
- `tests/snapshots/usage.json`, `tests/snapshots/loop/invoke/files/expected.json`: updated for the new usage text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: work with no gate key and a current accepted gate report | `tests/cli.rs:57745` `loop_engine_gate_refuses_accepted_report`: profile has no `gate`; manual `audit-gate.md` verdict `accepted`; `work` and `session wait` show `Stop: ID round 01: failed` and `Gate report: <rel> (verdict: accepted; the gate can not accept)`, no `Step: lead`, no `Step: closer`, no `Log: none`; issue stays `review`. Cruise case in the same test shows the same stop block with no lead or closer and status stays `review`. |
| D2: status main checks only the current round | `tests/cli.rs:10106` `loop_gate_audit_and_status`: after round 02 starts, round-01 accepted gate report lets `status ID` succeed with no gate refusal, `status ID 1` still refuses with the round-01 repair Next; round-02 accepted gate report makes `status ID` refuse with the round-02 repair Next. |
| D3: gate session form and prompt | `tests/cli.rs:17099` `loop_session_one_runs_one_role`: `invoke: "session"` profile with `gate` runs `session one ID audit --gate`; output starts `Step: 01-gate (claude, gate-model, low)`; the executed command gets `# Role: gate`, `You can not accept.` and `Continue: blt-loop audit ID --gate`; report exists and status shows `report gate: no findings [claude, gate-model, low]`; `session one ID gate` and `session start ID audit --gate` also start the gate role. |
| D3: gate session refusals and invalid forms | `tests/cli.rs:17099`: open issue `session one ID audit --gate` refuses `is open: start the developer handoff before audit.`; after another auditor report exists, `session start ID audit --gate` refuses `round 01 already has the audit report ...; the gate audit is the first audit of a round.`; invalid forms `dev --gate`, `--gate 2` refuse with usage. |
| D3: docs and usage list | `loop/roles/invoke.md:41-46`, `loop/README.md` Gate and internal forms, `src/loop/text.rs:66-72`; `tests/cli.rs:24968` `loop_shows_people_only_the_usage_forms` passes and prompt snapshots pass. |
| Round-01 contract points still hold | `gate` focused run: 6 + 23 tests pass; full suite 864 passed, 1 ignored. |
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
Fingerprint: HEAD 2aa0e89bd0301ca1fcc51b82c1b3384abcf0f0f0 diff 5f702624841b untracked e69de29bb2d1
