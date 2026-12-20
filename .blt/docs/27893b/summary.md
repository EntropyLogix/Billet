# Archive: B83

## Work

Added `devin` as a `blt-loop` agent for supervisor detection, profiles, role sessions, probes, and configuration:
- `src/loop/session.rs` and `src/loop/receive/audit.rs`: detect Devin from `DEVIN_TRACEPARENT` or `AI_AGENT` starting with `devin`, start role sessions with `/agents:blt-loop ROLE ID`, require a Devin session id for `session answer`, and support `session probe devin`.
- `src/loop/session/process.rs` and `src/loop/session/worker.rs`: run `devin` with `--process-model in-process --permission-mode dangerous --respect-workspace-trust false`, optional `--model`, `--export`, and `--resume` for answers; read `session_id` from `export.json`; ignore effort.
- `src/loop/config.rs`: accept `devin` in profiles and default agent maps, allow empty effort for Devin, and check `~/.agents/skills/blt-loop/SKILL.md`.
- `loop/roles/supervisor.md`, `loop/roles/config.md`, `loop/README.md`, and `README.md`: document Devin options, permissions, export, empty effort, and keeping `get_output` polling when Devin backgrounds `session wait`.
- Added tests and updated snapshots for supervisor detection, role sessions, probes, and config validation.

## Decisions

None.

## Rejected points

- Devin session id of the supervisor row (`src/loop/work.rs:149`): outside the contract; no Devin session variable is known.
- Detection order Devin before Claude: not reproduced; outside the contract.
- Devin reader in `blt-loop report`: outside the contract.

## Commits

2dba02a Support Devin in blt-loop

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/27893b/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/27893b/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/27893b/review/round-01/handoff.md'
