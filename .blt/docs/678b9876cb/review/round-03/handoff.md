# Handoff: B114, round 03

## Summary

Refusal checks read the command prefix and allow `bin/loop` in a path.

## Changes

- Remove the search for `bin/loop` in all of stderr. Keep the check for a line that starts with `blt-loop: `.
- Keep the exact `session one` refusal check, including the skill path and `Next:` line.
- Keep the test directory boundaries and cleanup from round 02.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 02 D1 (`lead-1`): check the refusal prefix outside paths | `tests/cli.rs:7722-7735` checks the exit code, empty stdout, expected text, and `blt-loop: ` line prefix. `loop_session_one_checks_the_loop_file_and_the_agents` passes in fresh `TMPDIR` paths under `tmp/` with `workspace` and with `workspace` plus `bin/loop`. The exact check at `tests/cli.rs:12459-12472` includes the skill path and `Next:` line. |
| `blt` does not find the parent registry | `init_and_nested_discovery` passes with `TMPDIR` under the worktree's `tmp/`. `tests/cli.rs:189-212` checks that `blt init` works, finds the new registry from a child, and refuses to nest another registry. |
| Round 01 D1: Git does not find the parent checkout | `loop_closer_refuses_a_registry_outside_the_repository` passes with `TMPDIR` under `tmp/` and `workspace:colon` in the path. `tests/cli.rs:15166-15208` checks the exact refusal and that it changes nothing. |
| Round 01 D2: clean runs remove their test roots | After `init_and_nested_discovery` in a fresh `TMPDIR`, `find "$TMPDIR/billet-tests" -mindepth 1 -print -quit` prints nothing. `tests/cli.rs:27-32` removes only the guard's root after a normal run. |
| Full suite and README gates | Each full suite run with default `TMPDIR`, with project `TMPDIR`, and with Rust 1.89 passes 13 unit and 290 CLI tests. Format, Clippy, and `git diff --check` pass. |

## Contract notes

None.

## Checks run

- With `CARGO_NET_OFFLINE=true` and `TMPDIR` unset: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet`: pass.
- With `TMPDIR` set to `tmp/b114-workspace.Gl3Vcx/bin/loop` (full path): `cargo test --locked --quiet`: pass.
- `cargo test --locked --test cli --quiet NAME -- --exact` passes for the three tests in the evidence table with the paths there.
- `git diff --check`: pass. After the probes, the worktree status lists only `tests/cli.rs`.
- Linux only. A full run with `:` in the path fails in tests that put paths from `TMPDIR` on `PATH`; see B117.

## Disputed

None.

## Unrelated problems recorded

- B117 (proposed): a colon in `TMPDIR` splits test paths added to `PATH`. For example, the `blt-loop` test shim is not found. The Git isolation test still passes with that path.

Worktree: /config/workspace/Billet-b114
Branch: b114-run-the-test-suite-with-scratch-files-under-project-tmp
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 81a187f9e73f untracked e69de29bb2d1
Change: ba8d2ec6236bd024adce810d7d3a870516447ff6
