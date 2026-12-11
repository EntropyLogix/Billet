# Handoff: B129, round 17

## Summary

Stage 3 rework only. D1 passes on Linux and catches M6. Stage 4 did not
start.

## Changes

- Add one Linux CLI test for recovery from a journal below a read-only
  notes root. No product code or golden files changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: stop with a journal in a fallback folder | `tests/cli.rs:37590-37647` sets the notes root to `0555`, stops `topic v2.db` with `SIGKILL` at the chapter index rename, and finds one active notes journal below the chapter and the new topic file on disk. |
| D1: next call | The same test runs `show v2.api` while the notes root is still read-only. It exits 0. The notes files match the old tree or the full new tree byte for byte. No journal or `*.tmp.*` file stays. This case gives the chapter write access, so it needs no refusal. The failed undo test at `tests/cli.rs:37306` still checks that a refusal names the real path. |
| D1: M6 | In a new source copy, change the guard in `slot_dirs` to `if true`. The new test fails at `tests/cli.rs:37631`: `show` exits 2, says the chapter index was not made by blt-loop, and does not report the journal. The same test passes without M6. The copy was removed; `git status --short` shows no extra paths. |
| Done when 2-4 and 10: stage 3 replays and gates | The full suite passes with 440 CLI tests and all 18 golden tests, including shell and Rust hand-off replay. `navigate/usage` covers navigator forms; see rounds 13 and 14 for the recorded and written cases and old shim changes. The round 16 tests for missing or read-only HOME and TMPDIR, and recovery after a change of TMPDIR, still pass. |
| Done when 3: other navigator items | `tests/cli.rs:36552`, `:36659` and `:36701` test no part write, no second thread number, and no new topic left after an index failure. `:36495` checks for temp and backup files. `navigate/linux-late-index-write` tests a fault after the topic file is written. The name check and read after a write are under Disputed. |
| Done when 3 and 8: earlier stages | `status/supervisor-next`, `status/unix-cwd-line-break`, `renamed/unix-path-line-break`, and `usage/version-warning` run in the golden suite. This round does not verify macOS or the later `session start` table. |
| Done when 1, 5-7 and 9; rest of Done when 2 | The second binary builds in the gates. Install, package, release, the last-stage switch, coverage of later commands, and final cross-OS runs are not verified in this round. |

## Contract notes

- No new written goldens or contract changes. The reasons for the
  existing written navigator cases are in rounds 13 and 14.
- The lock covers calls on the same real notes path or the same loop
  file. Other tools and power loss are not tested. `place` still needs
  write access to the loop file it changes.
- No macOS or Windows runtime check, push or CI run in night mode.

## Checks run

- `cargo test --locked -q --test cli loop_navigator_recovers_a_journal_under_a_read_only_notes_root`: pass; fails with M6 in the copy.
- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked -q --all-targets -- -D warnings`: pass.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: pass.
- `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`: pass.
- `git diff --check HEAD`: pass.

## Disputed

No new dispute. Rust checks names in memory and makes the index without
a read after a write. See round 13.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 975fc7341d53ccd5bd31b3aad537f54fc541306f diff b3611ee403fa untracked c238a003e829
