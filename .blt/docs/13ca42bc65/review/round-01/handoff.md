# Handoff: B125, round 01

## Summary

`receive`, `contribute` and `sync` print their numbered step list at start, a `Step N/M: NAME` line before each step (with the time when it can take more than a minute), and `Stopped at step N/M: NAME` before `Verdict:` and `Next:` on a stop. `work` prints `Planned roles: ...`, and each role session prints a `Step:` line before it starts. `loop/SKILL.md` tells the agent to say what will happen before `receive`, `contribute` or `work` and to read the `Steps:` and `Step` lines.

## Changes

- `src/loop/text.rs`: shared step list and step line text in `text::steps`.
- `src/loop/receive.rs`, `src/loop/receive/take.rs`, `src/loop/receive/contract.rs`: receive step plan (7 steps, or 2 for `--audit-only`), step lines, CI wait limit from the loop file, and stop lines on stops.
- `src/loop/sync.rs`, `src/loop/sync/contribute.rs`: sync and contribute step plans, step lines, and stop lines.
- `src/loop/work.rs`: `Planned roles:` line from the roles table.
- `src/loop/session.rs`: `Step:` line before each role session starts.
- `loop/SKILL.md`, `loop/README.md`: document the step lines and the one-line warning before long commands.
- `tests/cli.rs` and `tests/snapshots/loop/**`: updated expected output and added step and stop line checks.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `receive` prints the numbered 7-step list and all `Step N/M` lines | `tests/snapshots/loop/receive/take-accepted/expected.json:55` and `:83`; explicit line checks in `tests/cli.rs:37700` (`loop_receive_merges_a_fresh_issue_pull_request`), pass |
| `receive` audit step shows `a few minutes`; CI wait shows its limit from `ci_wait_seconds` | `tests/cli.rs:41604` (`loop_receive_ci_wait_uses_loop_file`) uses 1/900 and invalid values; snapshot line at `tests/snapshots/loop/receive/take-accepted/expected.json:55` shows `wait for CI (up to 30 minutes)`; pass |
| `receive --audit-only` lists its two steps | `tests/snapshots/loop/receive-audit/accepted-and-cache/expected.json` and `tests/snapshots/loop/receive-audit/workflow/expected.json`; pass |
| `receive` stop line at an ended CI wait is `Stopped at step 5/7: wait for CI` before `Verdict:` and `Next:` | `tests/cli.rs:47209` (`loop_receive_take_timeouts`), pass |
| `contribute` prints its 6-step list and `Step N/M` lines, including gates time; stop lines name the step | `tests/cli.rs:33767` (`loop_contribute_sends_a_local_issue_with_a_free_number`), `:33944` (`loop_contribute_checks_gh_before_it_syncs`), `:35368` (`loop_contribute_stops_at_a_failed_step_and_the_next_run_works`); pass |
| `sync` prints its 4-step list and `Step N/M` lines; stop lines name the step | `tests/cli.rs:33255` (`loop_sync_with_nothing_new_changes_nothing`), `loop_sync_fetch_failure_keeps_refs_and_allows_retry`, `loop_sync_keeps_number_text`; pass |
| `work` prints `Planned roles:` | `tests/cli.rs:12522` and `:15477`; `tests/snapshots/loop/work/run/expected.json:25`, `tests/snapshots/loop/work/profile/expected.json:31`, `tests/snapshots/loop/work/skill-paths/expected.json:40`; pass |
| Each role session prints a `Step:` line before `Started:` | `tests/cli.rs:12549` and session tests; `tests/snapshots/loop/session/launch-prompts/expected.json:37`, `tests/snapshots/loop/session/git-failure-after-start/expected.json:34`; pass |
| `loop/SKILL.md` tells the agent to say what happens and read the `Step` lines | `loop/SKILL.md:55`; `prompts::all_prompt_sources_have_snapshot_output` pass |
| README gates | `cargo fmt --all -- --check` pass; `cargo clippy --locked --all-targets -- -D warnings` pass; `cargo test --locked` 14 + 60 + 628 + 23 pass, 1 ignored; `cargo +1.89 test --locked` 14 + 60 + 628 + 23 pass, 1 ignored |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: pass
- `cargo clippy --locked --all-targets -- -D warnings`: pass
- `cargo test --locked`: pass (628 cli, 60, 14, 23 loop_prompts; 1 ignored)
- `cargo +1.89 test --locked`: pass (628 cli, 60, 14, 23 loop_prompts; 1 ignored)

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b125
Branch: b125-say-what-blt-loop-does-before-a-long-step
Fingerprint: HEAD b40e8b5d7b90a9b5c8ec27372187df9a3d219dd6 diff 111ec8dc8df8 untracked e69de29bb2d1
Change: 63a8130d55a4742e7feab3423334e9c4bf24cb4d
Change base: b40e8b5d7b90a9b5c8ec27372187df9a3d219dd6
Change tree: 1cfd6e395965f6894a451025c86b5e28d810dfc4
