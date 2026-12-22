# Handoff: B276, round 02

## Summary

Fixed round-01 decision items D1, D2, and D3. A `--role` or `--profile` change while a `preparation` stop waits now updates the stored stop's `Agents for ROLE:` lines with a new stop occurrence so cruise output and `blt-loop status ID` show the new agents. Each agent entry now shows its program, plus model and effort when set. The navigator, supervisor, and README text now state the same facts in Basic English, and prompt snapshots are updated. All README gates pass on `stable` and `1.89`.

## Changes

- D1 (`src/loop/engine.rs:1946-1972`, `src/loop/cruise.rs:797,1209,1235,1256-1263`): Cause: round 01 built `Agents for ROLE:` lines only when writing the stop in `src/loop/engine/driver.rs:1400`, and `PlannedChange` in `src/loop/cruise.rs` updated the issue's role table without updating a waiting `preparation` stop. Fix: added `engine::refreshed_preparation_stop_bytes`, which skips issues with a pending answer or a non-`preparation` stop, replaces the `Agents for ` lines from the new role table, assigns a new stop occurrence when the lines change so the driver re-announces the updated block, and writes the updated `stop` atomically in `publish_writes` with the role table update. Case group: any `--role` or `--profile` change taken in `PlannedChange` while a `preparation` stop waits (covered for both `--role` and `--profile`, plus unchanged lines return `None`).
- D2 (`src/loop/engine.rs:1912-1944`, `src/loop/engine/driver.rs:1400`): Moved `preparation_role_lines` to `src/loop/engine.rs` and added `format_agent` so each entry prints `agent (model, effort)`, `agent (model)`, `agent (effort)`, or `agent`; empty roles stay `Agents for ROLE: no agent`.
- D3 (`loop/roles/navigator.md:208-218`, `loop/roles/supervisor.md:33-39`, `loop/README.md:210-216`, `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`, `tests/snapshots/loop/work/profile/expected.json`, `tests/snapshots/loop/work/run/expected.json`, `tests/snapshots/loop/work/skill-paths/expected.json`): Put the `preparation` stop lines in their own bullet in `loop/roles/navigator.md`, aligned `loop/roles/supervisor.md` and `loop/README.md` with the same facts (seven `Agents for ROLE:` lines, order tried with `--profile` and `--role` applied, program plus model and effort when set, `no agent`, contract audit uses `lead`), and updated the five affected snapshots.
- Tests (`src/loop/engine.rs:2833-2854`, `tests/cli.rs:67914-68149`): Updated `loop_engine_preparation_stop_shows_role_agents` for `(model, effort)` and added a `claude` entry with neither model nor effort (loop file `{}` with `CLAUDECODE=1`), two `claude` entries with different models and efforts, an `agy` entry with only model, `--profile` with `--role`, and `gate` missing or `gate=none`. Added unit test `preparation_role_lines_show_model_and_effort_when_set` covering all four model/effort combinations and missing `gate`. Added `loop_engine_preparation_stop_updates_agents_on_change` for D1 (`--role dev=b` then `--role dev=c`, and `--profile one` then `--profile two`, verifying cruise output, `status ID`, and the `dev` agent launched after `prepare`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (`--role` change while `preparation` stop waits) | `tests/cli.rs:68028` `loop_engine_preparation_stop_updates_agents_on_change`: starts `navigate cruise ID --role dev=b`, checks `Agents for dev: codex (m-b, low)`, runs `navigate cruise ID --role dev=c`, asserts cruise output and `status ID` contain `Agents for dev: agy (m-c, low)`, answers `prepare`, and asserts `cruise-calls` has `dev agy ID` and not `dev codex ID`. Passed. |
| D1 (`--profile` change while `preparation` stop waits) | `tests/cli.rs:68028` `loop_engine_preparation_stop_updates_agents_on_change`: starts `navigate cruise ID --profile one`, checks `Agents for dev: claude (m-a, low)`, runs `navigate cruise ID --profile two`, asserts cruise output and `status ID` contain `Agents for dev: agy (m-c, low)` and `Agents for closer: agy (m-c, low)`, answers `prepare`, and asserts `cruise-calls` has `dev agy ID` and not `dev claude ID`. Passed. |
| D1 fault test fails without fix | Command: `cargo test --locked --quiet --test cli loop_engine_preparation_stop_updates_agents_on_change` before editing `src/loop/cruise.rs`. Failed (`exit 101`) at `tests/cli.rs:68040:5`: output was `Changed: B1: applies after the answer to the stop\nIssues:\n  B1  stop: preparation; dev=c\nNext: answer each stop above, then run blt-loop navigate cruise again\n` without `Agents for dev: agy (m-c, low)`. |
| D2 (two entries of one program, model/effort combinations, `no agent`, `--profile`, `--role`) | `tests/cli.rs:67914` `loop_engine_preparation_stop_shows_role_agents` asserts `claude (m-des1, high), claude (m-des2, low)`, `agy (m-arc)`, `no agent` (unset and `gate=none`), `--profile` + `--role`, and all `claude` with neither model nor effort (`{}` with `CLAUDECODE=1`). `src/loop/engine.rs:2833` `preparation_role_lines_show_model_and_effort_when_set` asserts both set, model only (`agy (m-arc)`), effort only (`codex (high)`), neither set (`claude`), `contract audit` matching `lead`, and `no agent`. Both passed. |
| D3 (role docs and snapshots) | `loop/roles/navigator.md:208-218`, `loop/roles/supervisor.md:33-39`, `loop/README.md:210-216`; `cargo test --locked --quiet --test loop_prompts` passed (`23 passed; 0 failed`). |
| Contract: seven role lines in order after `--profile` and `--role`, `no agent` when empty | `src/loop/engine.rs:1921-1944`, `tests/cli.rs:67914`, `tests/cli.rs:68028`. Passed. |

## Contract notes

None.

## Checks run

- `cargo test --locked --quiet --test loop_prompts`: pass (`23 passed; 0 failed`).
- `cargo test --locked --quiet --bin blt-loop preparation_role_lines_show_model_and_effort_when_set`: pass (`1 passed; 0 failed`).
- `cargo test --locked --quiet --test cli loop_engine_preparation_stop_shows_role_agents`: pass (`1 passed; 0 failed`) after updating the `plain` test env with `CLAUDECODE=1` and valid `model`/`effort` keys (`config.rs:245-251` rejects missing `model` or `effort` keys in profile entries and allows empty `effort` for `agy` and `devin`).
- `cargo test --locked --quiet --test cli loop_engine_preparation_stop_updates_agents_on_change`: failed before D1 fix (`exit 101`, missing `Agents for dev: agy (m-c, low)`), pass after D1 fix (`1 passed; 0 failed`).
- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass (no warnings).
- `cargo test --locked --quiet`: pass (`blt`: `14 passed; 0 failed`; `blt-loop`: `100 passed; 0 failed`; `cli`: `974 passed; 0 failed; 1 ignored`; `loop_prompts`: `23 passed; 0 failed`).
- `cargo +1.89 test --locked --quiet`: pass (`blt`: `14 passed; 0 failed`; `blt-loop`: `100 passed; 0 failed`; `cli`: `974 passed; 0 failed; 1 ignored`; `loop_prompts`: `23 passed; 0 failed`).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b276
Branch: b276-show-the-agents-of-every-role-at-the-preparation-stop
Fingerprint: HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff 7cfe74f8865d untracked e69de29bb2d1
