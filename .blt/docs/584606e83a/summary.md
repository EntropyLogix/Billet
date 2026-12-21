# Archive: B239

## Work

Added `--profile NAME` and repeated `--role ROLE=NAME[,NAME...]` options to `blt-loop session one ID ROLE`.

- `src/loop/session.rs`: parse `--profile` and `--role` alongside `--extra` and `--gate`, passing them to `config::read_loop_file` and `choose_roles` with the same checks as `blt-loop work`.
- Updated usage, help, role texts, and `loop/README.md` (`src/loop/help.rs`, `src/loop/text.rs`, `loop/roles/invoke.md`, `loop/roles/config.md`, `loop/README.md`).
- Updated snapshots (`tests/snapshots/usage.json`, `tests/snapshots/loop/config/forms/expected.json`, `tests/snapshots/loop/invoke/files/expected.json`).
- `tests/cli.rs`: updated usage assertions and added `loop_session_one_profile_and_role_options` covering both options, combinations, and refusal of bad names or values.

## Decisions

- Preparation (navigator, under decision 366): no designer, architect, or contract audit; lead auditor only, because the contract is small and clear.

## Rejected points

None.

## Commits

593c6d8 Let session one take --profile and --role

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/584606e83a/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/584606e83a/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/584606e83a/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/584606e83a/sessions.jsonl'
