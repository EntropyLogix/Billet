# Handoff: B192, round 01

## Summary

Added profile key `sessions`: a map from an agent to the most sessions of it
that run at the same time in the project (whole number 1 to 99, no entry:
no limit). Sessions of `work`, cruise, `session one` and manual `session
start` count. When a role would start and its agent is at the limit, the
engine takes the next free entry of the role's list. If none is free, the
issue waits, prints one `Step:` line, and takes no cruise place. Manual
starts and resumed question answers obey the same limit. `blt-loop config
--show` shows the key and `loop/README.md` describes it in Supervisor and
Navigator.

The contract did not name the profile key; chose `sessions`. Designer was
not reviewed and the UI changes; this non-interactive session could not ask
the person whether the designer goes first, so the contract was implemented
as written.

## Changes

- `src/loop/config.rs:299`, `:870`: validate `sessions` (agent names, whole
  1 to 99) and show it in the profile line of `config --show`.
- `src/loop/session_state.rs:12`, `:44`, `:57`, `:71`, `:96`, `:363`:
  `SessionLimits`, project-wide session lock, active-session count, room
  check, and reading the limits from the run file.
- `src/loop/engine.rs:155`, `:176`, `:203`, `:877`: waiting markers in the
  engine progress file and `sessions` in the run file.
- `src/loop/engine/driver.rs:306`, `:1403`: choose the next free role
  entry, wait with one `Step:` line, clear the wait on start/stop/answer,
  and release the parallel place while waiting for an agent.
- `src/loop/session.rs:76`, `:337`, `:404`, `:1049`, `:1086`, `:1221`,
  `:1531`: store limits per run, pick a free agent and refuse when none is
  free for manual starts, and check limits for `session one` and resumed
  question answers.
- `src/loop/cruise.rs:216`, `:419`, `:601`: keep limits in cruise settings
  for added issues and show the wait in the `Issues:` table.
- `loop/README.md:82`, `:688`: describe `sessions` in Supervisor and
  Navigator.
- `tests/cli.rs:56984` to `:57484`: eight tests for the new behavior.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Profile key gives the limit; config --show shows it; invalid values refused | `tests/cli.rs:57420` `loop_engine_session_limit_config_show_and_problems`: `config --show` contains `Profile one (default), rounds: 3, parallel: 2, sessions: claude 1, codex 2`; 0, 100, 1.5, "1", unknown agent and non-object each show their problem. Pass. |
| Two issues, one agent with limit 1: second waits, then starts (cruise) | `tests/cli.rs:56984` `loop_engine_session_limit_waits_then_starts`: first dev claude sleeps 2 s; second prints the wait line and `waits for agent claude` row; wait line appears once; second later starts and both close. Pass. |
| Two issues, one agent with limit 1: second waits, then starts (work) | `tests/cli.rs:57185` `loop_engine_session_limit_work_waits_then_starts`: two work engines on two issues; second prints the wait line once, later starts, both close. Pass. |
| With a second agent in the role list, second issue takes it | `tests/cli.rs:57054` `loop_engine_session_limit_takes_next_agent`: dev list claude then codex, claude limit 1; first starts claude, second starts codex and no claude line for second. Pass. |
| Waiting issue takes no cruise place | `tests/cli.rs:57112` `loop_engine_session_limit_waiting_takes_no_parallel_place`: manual claude session holds limit 1, parallel 1; first issue waits for claude, second issue still starts designer codex and is shown running. `tests/cli.rs:57272` covers a started issue that moves to a waiting role and releases its place. Pass. |
| Limit counts manual session start, both ways | `tests/cli.rs:57112`: a manual session started with `session start` blocks a cruise issue. `tests/cli.rs:57332` `loop_engine_session_limit_counts_manual_session_start`: a work run's claude session makes `session start` refuse with the limit message; after `session stop` the manual start succeeds. Pass. |
| Limits kept for an issue added to a running cruise | `tests/cli.rs:57378` `loop_engine_session_limit_applies_to_an_added_cruise_issue`: added second issue waits for claude and shows `waits for agent claude`. Pass. |
| README Supervisor and Navigator describe the key in Basic English | `loop/README.md:82-106` and `:688-706`; `cargo test --locked loop_shows_people_only_the_usage_forms`: passed. |
| Gates | `cargo fmt --all -- --check`: pass; `cargo clippy --locked --all-targets -- -D warnings`: exit 0; `cargo test --locked`: exit 0 (14, 0, 63, 746 passed with 1 ignored, 23, 0, 0 passed; 0 failed). |

## Contract notes

No contract note IDs in the header. The key name `sessions`, its range 1 to
99, and limit checks for `session one` and resumed question answers are
implementation choices; the contract left them open.

## Checks run

In `/config/workspace/Billet-b192`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0, no warnings.
- `cargo test --locked --quiet`: exit 0; results 14, 0, 63, 746 (1 ignored),
  23, 0, 0 passed, 0 failed.
- `blt-loop fingerprint`: `HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 5c9474e7817f untracked e69de29bb2d1`; no untracked file warning.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b192
Branch: b192-limit-sessions-of-one-agent-at-the-same-time-in-a-loop-run
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 5c9474e7817f untracked e69de29bb2d1
