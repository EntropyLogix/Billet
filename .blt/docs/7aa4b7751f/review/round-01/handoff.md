# Handoff: B126, round 01

## Summary

`blt-loop receive`, `sync` and `contribute` hold issue numbers with a registry hold file while they run. `blt add` and `blt update --number` refuse while the hold is active; a stale hold and a leftover receive worktree are reported with a `Next:` line. The new file `src/hold.rs` is a work file and stays uncommitted with the change.

## Changes

- Added `src/hold.rs`: `acquire`, `read`, `state` and `Guard` for the hold file `.blt/.hold.tmp-hold` with `command`, `started` and `pid` lines. The name matches the existing `.*.tmp-*` ignore rule, so Git ignores the hold as `.blt/.lock`.
- `src/commands.rs`: `add` and `update --number` refuse an active or left-behind hold before taking their lock; `check` text output adds a `Next:` line for `ProblemKind::HoldLeftBehind`.
- `src/check.rs`: `HoldLeftBehind` reports a hold whose process is gone; active holds are not problems.
- `src/loop/receive.rs`, `src/loop/receive/preflight.rs`, `src/loop/receive/audit.rs`: receive writes and removes the hold; it recovers its stale lock, marks its workspace, and at start removes a leftover temporary worktree or stops with `Next: git worktree remove --force PATH`; an old report worktree it cannot remove gets a `Next:` warning.
- `src/loop/sync.rs`, `src/loop/sync/contribute.rs`: sync and contribute hold numbers, ignore the hold path in their dirty-tree check, and pass the holder PID only to their own number update.
- `README.md`, `SPEC.md`, `loop/README.md`: document the hold and leftover worktree behavior.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Hold file has command, start time and PID; Git ignores it; removed at end | `src/hold.rs:4` and `:145`; `tests/cli.rs:2871` `tmp_ignore_rule_covers_nested_files` checks `git check-ignore .blt/.hold.tmp-hold`; `tests/cli.rs:2913` `number_hold_refuses_add_and_update_number_only` compares the exact file bytes, checks `billet::clock::valid_timestamp`, and checks the file is gone after `drop(guard)` |
| `add` and `update --number` refuse with command, start time and `Next: wait for it to end`; also without Git on `PATH` | `tests/cli.rs:2913` compares the exact stderr for both commands, runs `add` with `PATH` = `missing-bin` and gets the same error, and checks `.lock` is not created |
| `note` and `show` and other commands work during a hold | `tests/cli.rs:2913` runs `note`, `show`, `update --title` and `check` during the hold; all succeed and `check` prints `registry is clean` |
| Left-behind hold reported by `blt` and `blt check` with `Next:` | `tests/cli.rs:2970` `check_reports_a_left_behind_number_hold_with_next` checks exact text output including `Next: remove .blt/.hold.tmp-hold`, JSON fields, `add` and `update --number` refusals, and that `check` keeps the file; damaged-registry family test `damaged_registry_by_problem_kind` passes with the new `HoldLeftBehind` seed |
| Hold removed after a stop (sync, contribute, receive) | `tests/cli.rs:34378` and `:34400` `loop_sync_ends_on_term_and_the_next_run_works` check the hold exists with `command: blt-loop sync` and is gone after `SIGTERM`; `tests/cli.rs:33587` `loop_contribute_ends_on_term_and_the_next_run_works` and `:34021`/`:34058` `loop_sync_and_contribute_do_not_remove_the_worktree_of_a_run_that_goes_on` check contribute hold removal; `tests/cli.rs:38616` and `:38661` `loop_receive_audit_only_signal_cleans_up_worktree_and_lock` check receive hold exists and is gone after `TERM` and `INT` |
| Receive finds leftover temporary worktree at start: removes it or gives `Next:` | `tests/cli.rs:40523` `loop_receive_removes_a_leftover_worktree_at_start` checks removal from disk and Git; `tests/cli.rs:40558` `loop_receive_gives_next_for_a_leftover_worktree_it_cannot_remove` checks `Next: git worktree remove --force` and that the worktree stays; `tests/cli.rs:40691` `loop_receive_keeps_a_worktree_whose_reflog_holds_local_commits` checks the `Next:` line for an unremovable report worktree |
| Gates from the README pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` and `cargo +1.89 test --locked` all exit 0; test counts: 14 lib, 48 blt-loop unit, 581 CLI (1 ignored), 23 snapshot tests pass |

## Contract notes

No contract notes in the header.

## Checks run

- `cargo fmt --all -- --check` - passed.
- `cargo clippy --locked --all-targets -- -D warnings` - passed.
- `cargo test --locked` - passed: 666 passed, 1 ignored.
- `cargo +1.89 test --locked` - passed: 666 passed, 1 ignored.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b126
Branch: b126-hold-issue-numbers-while-receive-sync-or-contribute-runs
Fingerprint: HEAD 8c59caa825ed92826faa479f0ff63e9a3b4a4f5e diff 34d4967c4368 untracked e9fafc30af83
