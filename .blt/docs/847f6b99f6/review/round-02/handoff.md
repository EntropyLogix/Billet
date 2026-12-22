# Handoff: B259, round 02

## Summary

Fixed D1 (`lead-1`) in `loop_install_and_uninstall` so its 7 `blt-loop` calls pass the test `PATH` with the built `blt` first, and assert exit 0 with empty stderr. Verified with a fake old `blt` first on the outer `PATH`: before the fix, the full suite logged 7 `--version` calls from those 7 commands; after the fix, the full suite passed and logged no call. All README gates pass on Linux (`stable` and `1.89`).

## Changes

Round 02 (new since round 01):
- [tests/cli.rs](file:///config/workspace/Billet-b259/tests/cli.rs#L37949-L37959): In `loop_install_and_uninstall`, passed `.env("PATH", &path)` (where `path` puts `bin` of `CARGO_BIN_EXE_blt` first, line 37849) to `Command::new(skill.join("bin/loop"))` (6 skills) and asserted `usage.status.success() && usage.stderr.is_empty()` along with the stdout check.
- [tests/cli.rs](file:///config/workspace/Billet-b259/tests/cli.rs#L38082-L38092): In `loop_install_and_uninstall`, passed `.env("PATH", &path)` to `Command::new(other.join("blt-loop")).arg("flow")` and asserted `run.stderr.is_empty()` along with `run.status.success()` and the stdout check.

Kept from round 01 (unchanged logic; line numbers below `37949` shifted by round 02 edits):
- [src/loop/usage.rs](file:///config/workspace/Billet-b259/src/loop/usage.rs#L1929-L1945): In `usage_limit_keeps_recorded_deadline_on_replay`, replaced `touch -d @1797753600` (and its `#[cfg(unix)]` guard) with `File::set_modified`.
- [tests/cli.rs](file:///config/workspace/Billet-b259/tests/cli.rs#L22413-L22416): In `loop_work_engine_saves_a_real_failed_launch_after_info`, waited for `sessions/02/info` to be a file before asserting `sessions/01/engine_done` exists and `sessions` has 2 entries.
- [tests/cli.rs](file:///config/workspace/Billet-b259/tests/cli.rs#L79100-L79106): In `loop_navigator_shared_refuses_when_git_fails`, prepended `bin_dir` to `cmd`'s own `PATH` instead of the outer `PATH`.
- [tests/cli.rs](file:///config/workspace/Billet-b259/tests/cli.rs#L80015-L80021): In `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`, prepended `fake_git_dir` to `fake_command`'s own `PATH` instead of the outer `PATH`.

### Case group for D1 (`lead-1`)

Tests that run `blt` or `blt-loop` with the outer `PATH`, so `blt-loop` (`src/loop/version.rs:146-150`) runs `blt --version` on a `blt` outside the test build:
- `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` (`tests/cli.rs:79969`): fixed in round 01.
- `loop_navigator_shared_refuses_when_git_fails` (`tests/cli.rs:79070`): fixed in round 01.
- `loop_install_and_uninstall` (`tests/cli.rs:37845`): fixed in round 02 (`skill.join("bin/loop")` for 6 skills at line 37949, and `other.join("blt-loop") flow` at line 38082).

The fake `blt` probe below ran the full test suite and confirmed no other test calls the outer `blt`. The single ignored test (`loop_fixture_json` at `tests/cli.rs:43485`) is a JSON helper fixture, not a `blt` or `blt-loop` run. The `#[cfg(windows)]` block at `tests/cli.rs:39759` runs `skill_loop --version` (handled before `version::warn`). The `#[cfg(windows)]` sections in `tests/loop_prompts.rs` (lines 113, 121, 320, 1389, 1547, 1886) use `rust_entry(&sand)` or non-`blt` helpers.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 probe before round 02 fix | Fake `tmp/fakeblt-probe/blt` printing `blt 1.5.2` for `--version` and appending `date`, args, `ppid`, and `ps -o args= -p "$PPID"` to `calls.log` (exiting 99 for other args). `PATH="$PWD/tmp/fakeblt-probe:$PATH" cargo test --locked --quiet` exited 0 (`14`, `0`, `91`, `942` + `1` ignored, `23`, `0`, `0`), and `calls.log` recorded 7 `--version` calls, all from `loop_install_and_uninstall`: `loophome-.../.claude/skills/blt-loop/bin/loop`, `.agents/skills/blt-loop/bin/loop`, `.gemini/antigravity-cli/skills/blt-loop/bin/loop`, `.gemini/config/skills/blt-loop/bin/loop`, `.config/opencode/skills/blt-loop/bin/loop`, `.pi/agent/skills/blt-loop/bin/loop`, and `loopbin-.../blt-loop flow`. |
| D1 probe after round 02 fix | Same fake `tmp/fakeblt-probe/blt`, after `rm -f tmp/fakeblt-probe/calls.log`. `PATH="$PWD/tmp/fakeblt-probe:$PATH" cargo test --locked --quiet` exited 0 (`14`, `0`, `91`, `942` + `1` ignored, `23`, `0`, `0`), and `tmp/fakeblt-probe/calls.log` did not exist (`NO CALLS`). `tmp/fakeblt-probe` was then deleted. |
| D1 stderr assertions | `tests/cli.rs:37954-37959` asserts `usage.status.success() && usage.stderr.is_empty()` and `tests/cli.rs:38088-38092` asserts `run.status.success() && run.stderr.is_empty()`, so an outer old `blt` warning on stderr would fail the test even if `PATH` were dropped again. (Not run without `.env("PATH", &path)` in round 02; the before-fix probe logged the 7 calls that emit the warning.) |
| Test 1, 2, 3 on `billet-mac` | From round 01 (not re-run in round 02 because round 02 changed only `loop_install_and_uninstall`; verified in `.blt/docs/847f6b99f6/review/round-01/audit-lead.md` from `tmp/remote/billet-mac-20261222-102005.log`): test 1 `1 passed`, test 2 and sibling `2 passed`, test 3 `test3 ok 1/20` to `20/20`. |
| Test 1 on Windows | Not verified (now runs there after `#[cfg(unix)]` removal in round 01). |
| Full suite on `billet-mac` | Not verified (only tests 1, 2, and 3 ran on `billet-mac` in round 01). |
| README gates on Linux | `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked --quiet` (with fake `blt` first on `PATH`) exit 0; `cargo +1.89 test --locked --quiet` exit 0. |

## Contract notes

## Checks run

- Linux (`/config/workspace/Billet-b259`), round 02:
  - `cargo fmt --all -- --check` -> exit 0
  - `cargo clippy --locked --all-targets -- -D warnings` -> exit 0
  - `PATH="$PWD/tmp/fakeblt-probe:$PATH" cargo test --locked --quiet` -> exit 0 (`14` lib/main, `0` blt, `91` blt-loop, `942` cli with `1` ignored, `23` loop_prompts, `0` test_paths, `0` doc), `calls.log` absent (`NO CALLS`)
  - `cargo +1.89 test --locked --quiet` -> exit 0 (`14` lib/main, `0` blt, `91` blt-loop, `942` cli with `1` ignored, `23` loop_prompts, `0` test_paths, `0` doc)
- `billet-mac`: not re-run in round 02 (round 01 log `tmp/remote/billet-mac-20261222-102005.log` covers tests 1, 2, and 3, 20/20).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b259
Branch: b259-fix-tests-that-fail-on-macos
Fingerprint: HEAD 57f3496fd720a24dc2b3c0ef7d59d9ae9c0c0df1 diff c40328395217 untracked e69de29bb2d1
Change: b86bc6eb0b8c1e151aba858790c852f48587dc79
Change base: 57f3496fd720a24dc2b3c0ef7d59d9ae9c0c0df1
Change tree: 3948f1be5772c4acf7b02d3e46ccb4332438a6fe
