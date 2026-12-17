# Handoff: B182, round 01

## Summary

Added per-round stats records in `.blt/stats.jsonl`, the `blt-loop stats`
command, and the loop file `"stats"` setting. Records keep the issue, round,
role, agent and model (or `by hand`), start and end time, verdict, findings
and changes by priority. Archive keeps and commits the stats file.

## Changes

- New `src/loop/stats.rs`: record collection from round documents and
  `sessions.jsonl`, atomic upsert to `.blt/stats.jsonl`, and the
  `blt-loop stats [--by agent|role|issue] [--json]` command.
- Round documents give designer, architect, contract-audit, dev, lead and
  extra auditor records. A blt-loop session gives agent and model; a role
  started by hand gives `by hand`.
- Session worker, session wait/stop and archive finish collect records.
  The closer commit and the archive commit include `.blt/stats.jsonl` when
  it exists.
- `"stats": "on"|"off"` loop file setting, validation in `config.rs`,
  `Stats: on|off` line in `blt-loop config` and `config --show`.
- Updated `loop/roles/config.md`, `loop/roles/navigator.md`,
  `loop/README.md`, `README.md`, `loop/SKILL.md` and help usage.
- Updated prompt/config snapshots and added tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| One record per issue, round, role with agent, model, times, verdict, findings and changes by priority | `src/loop/stats.rs:473` (`collect_records`), `src/loop/stats.rs:1042`; `tests/cli.rs:13049` checks records after two rounds and archive |
| Cruise and blt-loop sessions give agent and model; archive keeps records | `tests/cli.rs:13049` runs two cruise rounds with claude then codex, archives, and checks `.blt/stats.jsonl` records and `stats --by agent --json` counts and models |
| A role started by hand shows `by hand` | `tests/cli.rs:13130` runs `blt-loop dev` directly and checks record agent/model are `by hand` and stats output |
| Setting off writes no record and stats says collection is off | `tests/cli.rs:13161` runs with `{"stats":"off"}`, asserts no `.blt/stats.jsonl`, plain and JSON off output; `src/loop/config.rs:1166` validates `on`/`off` |
| Stats file committed and survives archive | `tests/cli.rs:22882` archive test asserts archive commit adds `.blt/stats.jsonl`; `tests/cli.rs:13049` asserts file remains after `archive --finish` |
| Navigator role text and config role text cover stats and quality notes | `tests/cli.rs:13187`; `loop/roles/navigator.md:110`, `loop/roles/config.md:71`, `loop/roles/config.md:98` |
| Gates pass | `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked`: 703 passed, 1 ignored, 0 failed |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked` (14 lib + 60 blt-loop unit + 606 CLI + 23 prompt snapshot = 703 passed, 1 ignored)
- `blt-loop fingerprint` in the worktree

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b182
Branch: b182-keep-round-stats-after-archive-and-show-them-by-agent
Fingerprint: HEAD c478f220f563d8b72c7ff24fcc3dd70d130d6caa diff 018894cd6bfd untracked 59fdcdff80e6
