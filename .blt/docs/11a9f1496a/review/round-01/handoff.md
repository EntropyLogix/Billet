# Handoff: B197, round 01

## Summary

Implement the pre-audit gate: `blt-loop audit ID --gate` with `loop/roles/gate.md`, a gate report that can not accept, status and `Next:` handling, a gate role in work and cruise profiles, tests, and README text.

## Changes

- `loop/roles/gate.md`: the gate role text from the contract.
- `src/loop/review_role.rs`: `audit ID --gate` prompt and template; refuse non-review issues and rounds that already have an audit report; refuse an accepted gate report in lead and extra audits; `Continue: ... --gate`.
- `src/loop/status.rs`: gate report and verdict in status and round detail; gate `Next:` cases; refuse `accepted` and `accepted with notes` gate reports (message and repair command); gate session maker.
- `src/loop/engine/driver.rs`: start the gate before the lead when the profile has a gate entry, in every round and after lead `changes needed`; gate result handling, accepted refusal stop, rework in work and stop in cruise.
- `src/loop/session.rs`: gate role checks for the engine; refuse lead and extra starts while the gate report is accepted.
- `src/loop/config.rs`: optional profile `gate` role validation and table rows.
- `src/loop/work.rs`: gate in planned roles order.
- `src/loop/accept.rs`, `src/loop/close.rs`: refuse acceptance and close while the gate report is accepted; count a running gate session as an audit.
- `src/loop/stats.rs`: gate report records under role `gate`.
- `src/loop/text.rs`, `loop/SKILL.md`: usage and skill syntax include `audit ID --gate`; embed gate role text.
- `README.md`, `loop/README.md`, `loop/roles/config.md`, `loop/roles/navigator.md`: document the gate, its profile key, when to use it, and the cruise work contract answer.
- `tests/cli.rs`, `tests/loop_prompts/prompts.rs`, snapshots: tests for all contract points and the gate prompt snapshot.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `audit ID --gate` runs the gate: gate, common and auditing texts, not lead; gate is first audit | `tests/cli.rs:10106` `loop_gate_audit_and_status`: prompt has `Role:  gate`, `# Role: gate`, `# Auditing rules`, common rules, no lead or auditor text; `audit-gate.md` template created; prompt refuses when an `audit-lead.md` report exists; open issue refuses |
| Gate role text word for word | `loop/roles/gate.md` matches the contract text byte for byte; prompt snapshot `tests/snapshots/loop/audit/review-checkout/expected.json` call 11; `tests/loop_prompts.rs` `all_prompt_sources_have_snapshot_output` passes |
| Gate on `no findings` writes only its report; `Next:` names the lead; lead reads gate report | `tests/cli.rs:10106`: no `decision.md` after gate start; status has `report gate: no findings [by hand]` and `Next: blt-loop audit ID (the lead; reports: gate)`; round detail has gate report verdict; lead prompt lists `audit-gate.md (auditor report)` |
| Gate on `changes needed` with decision goes to rework with no lead audit | `tests/cli.rs:10106`: status has `Next: blt-loop audit ID --gate (the gate returns it with blt rework)`; after `blt rework` Next is `blt-loop dev ID` and no lead; `tests/cli.rs:57357` work round 01 has gate `changes needed`, no lead round 01, then dev round 02 |
| Gate `changes needed` with no decision sends round to lead as `no findings` | `tests/cli.rs:10106`: status shows `report gate: changes needed, 1 finding (P2: 1)`, `decision: none`, Next lead with reports `gate`; `tests/cli.rs:57357`: work gate `changes needed, no decision` goes to lead accepted with no dev round 02 |
| Gate report with `accepted` is refused | `tests/cli.rs:10106`: status main, status round, lead audit, extra audit, accept and close all refuse with the accepted gate message and repair Next; `tests/cli.rs:57581` engine stops with failed and `the gate can not accept`; role text has no accepted verdict |
| `accepted with notes` gate report also refused | `tests/cli.rs:10106`: status refuses with verdict `accepted with notes` and the gate message |
| Gate report verdict and findings in `blt-loop status` | `tests/cli.rs:10106`: main status `report gate: no findings`, missing Verdict section repair, `changes needed, 1 finding (P2: 1)`, round detail full verdict and title; `tests/cli.rs:57357`: status shows `report gate: no findings [codex, m-gate, low]` |
| Gate runs in every round of work with a gate key, also after lead `changes needed` | `tests/cli.rs:57357`: gate round 01 `changes needed` then gate round 02 `no findings`; after lead round 01 `changes needed`, dev round 02, gate round 02, lead round 02 accepted |
| Work with no gate key works as before | `tests/cli.rs:57357`: profile without `gate` runs lead round 01 accepted and has no `Step: gate`; existing work/cruise tests pass |
| Gate profile key, validation, config display, planned roles | `src/loop/config.rs:1299` `gate_profile_key_is_an_optional_role_entry`: `gate` accepted, bad key rejected, empty list rejected, `profile_table` has gate row; `tests/cli.rs:57357`: work header has `gate       codex, m-gate, low`, `Planned roles: designer, architect, dev, gate, lead, closer`, `config --show` has gate row |
| Round kind of gate equals lead (`first`, `full`) | `tests/cli.rs:10106`: gate and lead round 01 both `first round`; `tests/cli.rs:10377` `loop_gate_and_lead_round_kind_matches`: both round 03 `full round (the two last decisions both have a P1 or P2 item)` |
| Gate and lead in one round count as one round for the limit | `tests/cli.rs:57540` `loop_engine_gate_counts_round_once_at_limit`: gate and lead round 01 then `Stop: B1 round 01: round limit  Count: 1 of 1` |
| Cruise reads gate agent from profile | `tests/cli.rs:57620` `loop_engine_cruise_uses_gate_agent_from_profile`: `Step: gate B1, agent codex, round 01, no findings` before lead accepted, closed |
| Issue status stays `review` while gate works; gate report accepted does not close | `tests/cli.rs:57581`: status stays `review` with accepted gate report; `tests/cli.rs:10106`: close refuses accepted gate report; no new issue states |
| README documents the gate, its key, when to use it | `tests/cli.rs:10106` checks `loop/README.md` gate section, refusal, cheap-agent use, `"gate"` profile key and cruise profile; `README.md` also has the gate summary |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`: passed.
- `cargo test --locked`: passed, 864 passed, 1 ignored.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b197
Branch: b197-pre-audit-gate-a-cheap-auditor-that-can-not-accept
Fingerprint: HEAD 2aa0e89bd0301ca1fcc51b82c1b3384abcf0f0f0 diff c6e880c51f41 untracked e69de29bb2d1
