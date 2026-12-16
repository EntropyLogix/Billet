# Handoff: B171, round 02

## Summary

Fixed OpenCode log parsing when a non-JSON line starts with `{` and added tests for missing OpenCode session IDs on resume and OpenCode skill lookup order (`lead-1`, `lead-2`, `lead-3`).

## Changes

- `src/loop/report/transcript.rs`: in `tokens_from`, removed the early check on the first `{` line for `opencode` so `opencode(&refs)` skips non-JSON `{` lines and counts valid `step_finish` lines (`lead-3`). Added unit test `opencode_tokens_skip_non_json_brace_line`.
- `src/loop/config.rs`: extracted `opencode_skill_file` from `skill_file` and added unit test `opencode_skill_file_checks_order_and_fallback` for the lookup order (own path, `~/.claude`, `~/.agents`) and own-path fallback (`lead-2`).
- `tests/cli.rs`: updated `FAKE_AGENT` to omit `sessionID` on trailing lines when `FAKE_NO_ID` is set and to print a `{not json` line when `FAKE_BRACE_NOISE` is set; added `loop_work_without_a_loop_file_in_opencode_and_its_skill_check` (`lead-2`) and added `session answer` without `sessionID` (`lead-1`) and `report` with `{not json` noise (`lead-3`) to `loop_sessions_run_opencode`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `lead-1` (`session answer` without `sessionID` is refused) | `tests/cli.rs:13700` inside `loop_sessions_run_opencode` runs `session start` with `FAKE_NO_ID=1` and `FAKE_ACT=question`, then checks `session answer` is refused with `the opencode session id of 01-dev is not in its log, so blt-loop cannot resume it.`. Mutant check: removing `"opencode"` from `needs_sid` at `src/loop/session.rs:1260` caused `cargo test --quiet --locked --test cli loop_sessions_run_opencode` to fail (`assertion left == right failed: loop ["session", "answer"] must refuse: left: Some(0), right: Some(2)`), then restored. |
| `lead-2` (OpenCode skill lookup order and fallback) | `src/loop/config.rs:984` `opencode_skill_file_checks_order_and_fallback` checks `opencode_skill_file` (`src/loop/config.rs:589`) returns `own` when none exist (with `XDG_CONFIG_HOME` and empty `XDG_CONFIG_HOME`), then `~/.agents` when only it exists, `~/.claude` when both `~/.claude` and `~/.agents` exist, and `own` when all three exist. `tests/cli.rs:13498` `loop_work_without_a_loop_file_in_opencode_and_its_skill_check` checks `blt-loop work` refuses missing skill with own path (`XDG_CONFIG_HOME` and default `~/.config`), passes with `~/.agents`, `~/.claude`, and own path, then refuses again after removal. Mutant checks: returning `claude` as fallback failed `opencode_skill_file_checks_order_and_fallback`; checking `~/.claude` before `own` failed; checking `~/.agents` before `~/.claude` failed; all restored. |
| `lead-3` (`report` counts valid `step_finish` lines after a non-JSON `{` line) | `src/loop/report/transcript.rs:497` `opencode_tokens_skip_non_json_brace_line` checks `tokens_from` (`src/loop/report/transcript.rs:338`) returns `[Some(10), Some(8), Some(7), Some(2)]` when `{not json` precedes a valid `step_finish` line and `None` when only `{not json` is present. `tests/cli.rs:13732` inside `loop_sessions_run_opencode` starts `dev` with `FAKE_BRACE_NOISE=1` and checks `report` shows `10 8 7 2`. Pre-fix check with the first-`{`-line check restored caused both tests to fail (`opencode_tokens_skip_non_json_brace_line` panicked on `None`; `loop_sessions_run_opencode` got `["n/a", "n/a", "n/a", "n/a"]` instead of `["10", "8", "7", "2"]`). |
| Gates from the README | `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, `cargo +1.89 test --quiet --locked`, and `git diff --check` all exited 0 after the final edit. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --quiet --locked`: passed (exit 0; 14 lib, 50 bin `blt-loop`, 580 CLI + 1 ignored, 23 prompt/snapshot tests).
- `cargo +1.89 test --quiet --locked`: passed (exit 0; 14 lib, 50 bin `blt-loop`, 580 CLI + 1 ignored, 23 prompt/snapshot tests).
- `git diff --check`: passed (exit 0).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b171
Branch: b171-support-opencode-in-blt-loop
Fingerprint: HEAD 4f99d414ba652af7614a1daaf97772bbcdc07dc2 diff 7b67e0fe8be1 untracked e69de29bb2d1
Change: 94a7d0c0ba0312449797e062ed3765c8d42ec2bb
Change base: 4f99d414ba652af7614a1daaf97772bbcdc07dc2
Change tree: 32c1508db9f1a55d0750a501444bebc79b55dc96
