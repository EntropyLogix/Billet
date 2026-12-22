# Handoff: B276, round 01

## Summary

The preparation stop now shows one line for each startable role with its agents in the order tried, after the profile and `--role` choices, and says `no agent` when a role has none.

## Changes

- `src/loop/engine/driver.rs`: added `preparation_role_lines` (line 2564) and appended its lines to the preparation stop (line 1400). Contract audit reads the `lead` entries.
- `tests/cli.rs`: added `loop_engine_preparation_stop_shows_role_agents` (line 67914).
- `loop/README.md` (line 210), `loop/roles/supervisor.md` (line 33) and `loop/roles/navigator.md` (line 208): documented the new stop lines.
- `tests/snapshots/loop/navigate/place/expected.json`, `tests/snapshots/loop/navigate/start/expected.json`, `tests/snapshots/loop/work/profile/expected.json`, `tests/snapshots/loop/work/run/expected.json` and `tests/snapshots/loop/work/skill-paths/expected.json`: updated the prompt snapshots.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Preparation stop lists all seven roles in order with agents after the profile | `tests/cli.rs:67940` in `loop_engine_preparation_stop_shows_role_agents` (`tests/cli.rs:67914`) checks the whole stop block: designer `codex, claude`, architect `agy`, contract audit `agy, codex`, dev `claude, codex`, gate `no agent`, lead `agy, codex`, closer `codex`. `src/loop/engine/driver.rs:2564` builds the lines from `engine::table_settings`. |
| `--role` over a profile and `--profile` | `tests/cli.rs:67986` checks `--profile one` with `--role designer=b,a`, `dev=b,a`, `gate=c`, `lead=c,b`: designer `codex, claude`, architect `claude`, contract audit `agy, codex`, dev `codex, claude`, gate `agy`, lead `agy, codex`, closer `claude`. |
| A role with no agent says so | `tests/cli.rs:67940` checks a profile without gate gives `Agents for gate: no agent`; `tests/cli.rs:67999` checks `--role gate=none` also gives `Agents for gate: no agent`. |
| Documentation updated | `loop/README.md:210`, `loop/roles/supervisor.md:33`, `loop/roles/navigator.md:208`. |
| Snapshots updated | `cargo test --locked --quiet --test loop_prompts`: exit 0, 23 passed, 0 failed. |

## Contract notes

No contract notes.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; lib 14 passed, bin 0, 99 passed, CLI 973 passed and 1 ignored, loop_prompts 23 passed, doc tests 0; 0 failed.
- `cargo +1.89 test --locked --quiet`: exit 0; same counts and results.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b276
Branch: b276-show-the-agents-of-every-role-at-the-preparation-stop
Fingerprint: HEAD ea660dde884cfaf0928936036d6828aead0256d5 diff ce5bac3c7e0b untracked e69de29bb2d1
