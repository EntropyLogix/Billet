# Handoff: B129, round 02

## Summary

Stage 0 is ready for audit. This round fixes D1-D6. No command was ported.

## Changes

- Record and replay the shell in the test HOME with a fixed skill version.
- Keep literal `~/` and `~\` apart from the full HOME path.
- Check the recorder and replay paths, not just their helpers.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/loop_golden.rs:723`: two `v1.5.0` recordings of `flow` with a `blt 1.5.1` stub have the same `expected.json` bytes. The test checks exit 0 and the exact warning with `~/loop/install.sh`, then replays the golden with the worktree script. The no-args recipe now fixes `blt --version` at `1.5.0`. |
| D2 | `tests/loop_golden.rs:1016-1028`: the same `x` under the full HOME path becomes `<home>/x` or `<home>\x`; `~/x` and `~\x` stay as printed. |
| D3 | `tests/loop_golden.rs:749`: the recorder runs against a test repo tagged `v1.5.0` with a different script. It refuses the blob and writes no `expected.json`. |
| D4 | `tests/loop_golden.rs:775`: the same record path as `loop_goldens` leaves the `written` case's `expected.json` bytes unchanged. |
| D5 | `tests/loop_golden.rs:792`: the unported sample runs in shell mode and fails on a wrong golden. `modes` also refuses when a required shell or supported case has no replay mode. |
| D6 | `tests/loop_golden.rs:805`: `blt --version` has no stub reply and the whole case fails with `unexpected tool call`. |
| Done when 2; G1-G3 | `tests/loop_golden.rs:503-575` records with `git archive v1.5.0 loop` and checks the script blob. `record_flag` rejects record mode outside Linux. In a temp clone, the no-args sample recorded and replayed twice; both recordings matched the checked-in bytes. `git check-attr text -- tests/golden/loop/usage/no-args/expected.json` gave `text: unset`. There are no checked-in `written` cases. |
| Done when 2; G4, G6 | `snapshot_reports_what_changed` checks changes, removals and additions. `normalizer_kinds_and_anchors` checks the tokens, including durations, and bytes outside the rules. `commit_names_from_two_repos` checks commit names, rejects a swapped commit ID, and keeps blob and tree IDs. `stub_dispatches_and_refuses` checks args, replies and error bytes. |
| Done when 4 and 10; G7 | See Checks run. No Rust command is ported, so there is no Rust hand-off to test. `tests/cli.rs` is unchanged. |
| Done when 1, 3, 5-9; G5 | Not verified in stage 0. The Linux warning test checks the harness, not the Rust warning. Full command coverage, Windows and macOS runtime checks, the binary, packaging and install are for later stages. No runner from this branch was installed. |
| Q1-Q3, QA, QB | Only stage 0 fixes, against the branch base. No commit and no installer change. Lead audit, acceptance, and the person's stage commit still come before stage 1. |

## Contract notes

- Not done: one role start check and the `Next:` rule (stages 2 and 13).
- Not done: one-step navigator writes, thread count, temp file cleanup,
  name errors, and topic index rollback (stage 3).
- Not done: final line break in the working directory (a later registry
  case) and in the program path (stage 1).

## Checks run

- `cargo fmt --check` and `cargo clippy --locked --all-targets --quiet -- -D warnings`: pass.
- `cargo test --locked --quiet --test loop_golden`: 11 passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`:
  454 passed on each (13 unit, 430 CLI, 11 golden tests), 0 failed.
- `cargo check --locked --quiet --target x86_64-pc-windows-msvc --test loop_golden`
  and `git diff --check`: pass. This is a Windows compile check, not a run.
- Probes in a temp clone: each D1-D6 test caught its own change: wrong
  replay version, tilde folded into HOME, no blob check, record a
  `written` case, no shell mode, or no stub call check. Same worktree
  status after the probes.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 67a8f6bf3caef0d7bcd782ddabf8b9c58866b904 diff 7ed4483f62ff untracked 6e910128862b
