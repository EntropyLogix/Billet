# Handoff: B226, round 01

## Summary

Named agents in `supervisor.agents`, names in profile role entries, `--role` for `work` and cruise, per-issue profiles with own rounds and sessions, choice changes in a running cruise, `Changed:` and `Issues:` texts, refusals before writes, and the texts and docs. All gates pass.

## Changes

- `src/loop/config.rs`: check and show `supervisor.agents`; names in role entries with exact paths; `config --show` `Agents:` part and problems; resolve names in profile tables.
- `src/loop/session.rs`: parse and resolve `--role`; names in profiles; choice metadata in the issue role file; profile parts; table helpers.
- `src/loop/cruise.rs`: `--role` option; start, add and change; default profile snapshot and header; `Issues:` choice suffix; `Changed:` and `Closed, not changed:` lines; refusals before writes and before ended-run reads; role wait-mark clearing.
- `src/loop/work.rs`: `--role` for new runs; header `Roles:` line; keep-choice line for existing runs; extra-auditor count counts roles, not entries.
- `src/loop/engine/driver.rs`: usage marks by agent, model and effort; roles removed from the choice give no failed or no-agent-left stop; prepare-window choice check; fresh issue session limits at start.
- `src/loop/receive/audit.rs`: resolve named agents in audit lead and extras.
- `src/loop/text.rs`, `src/loop/help.rs`, `loop/README.md`, `loop/SKILL.md`, `loop/roles/navigator.md`, `loop/roles/config.md`: usage, names, options and `--profile` scope.
- `tests/cli.rs` and snapshots: new tests and updated expected texts.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. `supervisor.agents` check; name rule; same entry fields and `peak_hours` | `tests/cli.rs:66922` (`loop_agents_config_show_names_and_problems`) checks `Agents:` lines with peak hours, bad entry key path, bad names `""`, `none`, `a,b`, `a=b`, `a b` |
| 2. Name rule and paths in point 4 | `tests/cli.rs:66922` asserts `supervisor.profiles.P.dev[1]`, `audit.lead[0]`, `audit.extra[0][1]`, `closer`, `supervisor.agents.a`, and `the file has no named agents` |
| 3. `config --show` with named agents and old file | `tests/cli.rs:66922` asserts `Agents:` and checks an old file has no `Agents:` part; full config snapshots updated and pass |
| 4. Names in `work`, cruise, `session one`, `receive` | `tests/cli.rs:67055` (work), `tests/cli.rs:67211` (cruise), `tests/cli.rs:68192` (session one), `tests/cli.rs:68261` (receive audit lead and extra) |
| 5. `--role` roles, lists, lead=contract auditor, audit=A,B, gate=NAME/none | `tests/cli.rs:67055` (Roles line, dev list, audit list, lead, gate off), `tests/cli.rs:67778` (audit list order and one extra auditor), `tests/cli.rs:67892` (gate off while running; gate on without profile gate) |
| 6. `--role` and `--profile` refusals; usage lines; stop options | `tests/cli.rs:67055` and `tests/cli.rs:68039`; `tests/cli.rs:27405` usage forms; `tests/cli.rs:61421` cruise add and ended read |
| 7. Default profile of the run, header, added ID default and refusal | `tests/cli.rs:67271` (start with `--profile night` header says default `one`; added without profile uses `one`), `tests/cli.rs:68219` (`Profile: no default; an added issue needs --profile`; refusal lists `one, two`) |
| 8. Two issues with different developers; added role/profile | `tests/cli.rs:67211` (two running dev agents and calls codex/claude), `tests/cli.rs:67271` (added with role and with profile) |
| 9. Round and session values from issue profile; restart; profile change keeps limit, changes sessions; run `--rounds` | `tests/cli.rs:67358` reads issue `run`: start `limit=5`, `audits=5`, `sessions={"claude":1}`; kill and restart keeps them; `--profile two` keeps limit/audits and sets `sessions={"codex":2}`; added with profile `two` has `limit=9`, `audits=9`, `sessions={"codex":2}` |
| 10. Change during running role; other roles stay; profile removes earlier roles; default profile removes choice | `tests/cli.rs:67436` asserts `Changed: ... running: dev (claude)`, `; dev=a; lead=b`, then `; profile night`, then no suffix; `tests/cli.rs:67436` |
| 11. Change at stop; next start uses new agent | `tests/cli.rs:67517` asserts `applies after the answer to the stop`, stop row `; lead=b`, and round two lead codex |
| 12. Question stop; session waits; same session resumes; stop while extra auditor runs | `tests/cli.rs:67517` asserts `waits for an answer: dev (claude)`, resumed session, and next lead codex; `tests/cli.rs:68301` asserts a plain stop plus running extra auditor gives `applies after the answer to the stop; running: audit-2 (claude)` and table suffix `; lead=b` |
| 13. Prepare-window change; old prepared agent not started | `tests/cli.rs:67621` blocks `blt claim`, asserts `Changed: ... applies from the next role` with no `running:`, and calls contain dev codex only |
| 14. Usage-limit list next entry; identity by agent, model, effort | `tests/cli.rs:67668` asserts claude then codex; after change `same,higher`, same triple does not start, higher effort starts, two dev sessions low/high; list order for audit in `tests/cli.rs:67778` |
| 15. `audit=A,B` with profile two extras; change while both run | `tests/cli.rs:67778` asserts running `audit-2 (claude), audit-3 (codex)`, suffix `; audit=b,a`, lead runs, no new extra session |
| 16. `gate=none` while gate runs; `gate=NAME` without gate | `tests/cli.rs:67892` asserts `Changed` running gate, suffix `; gate=none`, one gate call, then gate on starts gate codex |
| 17. Choice stays after restart; ends when issue leaves run | `tests/cli.rs:67987` asserts choice in roles file after kill/restart, then readded issue runs claude with no choice metadata |
| 18. `work --role` new and existing | `tests/cli.rs:67055` asserts `Roles:   dev=b,a; gate=none; audit=b,a; lead=g`, resolved rows, attached run keeps rows and prints keep line |
| 19. Refusals change nothing; two IDs with one bad; ended run events unread | `tests/cli.rs:68039` snapshots roles and queue unchanged, checks all listed option refusals, a bad ID after a good ID, stop options with the usage line, and an ended run keeps `events`/`events.offset`/`end`; no named agents refusal with `Next: the person runs blt-loop config`; `tests/cli.rs:67055` work refusals |
| 20. Old loop file without agents works as before | Existing suite passes; `tests/cli.rs:66922` asserts old file has no `Agents:`; old config snapshots and engine tests pass |
| 21. Docs and usage describe names, options, `--profile` scope | `tests/cli.rs:27405` checks usage forms; `tests/loop_prompts` checks README, SKILL and role snapshots; docs updated in `loop/README.md`, `loop/SKILL.md`, `loop/roles/navigator.md`, `loop/roles/config.md`, `src/loop/text.rs`, `src/loop/help.rs` |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 14 + 75 + 827 passed, 1 ignored, 23 loop prompt tests passed.
- `git diff --check`: exit 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b226
Branch: b226-choose-agents-for-each-issue-in-cruise-named-agents-and-role
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff e802a4a108df untracked e69de29bb2d1
