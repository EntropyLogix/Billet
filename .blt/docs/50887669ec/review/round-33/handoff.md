# Handoff: B129, round 33

## Summary

Stage 9 ports `sync` to Rust. Stage 8 was already committed as `9a450cc`.
Only `sync` changes entry in this round.

## Changes

- `sync` checks the checkout, sessions and work before it fetches. It
  replays local commits in a temporary worktree, merges open issue files
  and drops changes to issues closed upstream.
- It saves the replay map before moving main, then gives local issues
  numbers after the upstream numbers. The shell `contribute` can read
  the map and sees the same lock.
- `sync` runs `git` and `blt` from `PATH`. Rust reads the Git archive and
  does the file work. `contribute`, `receive`, `work` and `session` stay
  in the shell.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: reference | `BLT_LOOP_GOLDEN=record BLT_LOOP_GOLDEN_RECORD_PREFIX=sync/ cargo test --locked -q --test loop_golden loop_goldens -- --exact` ran before the Rust port. The later `checks-remote` split and the extra calls in `new-none` were recorded with the same recorder. All 12 recipes are `recorded`; none is `written`. |
| D1: no new commits or no replay | `sync/new-none` checks no change, a move to upstream with no local commits, and a second no-change call. `tests/cli.rs:31396` refuses any attempt to pick a patch already upstream, then checks the main tip and absence of a replay map. |
| D1: replay, drop and merge | `sync/replay-one`, `sync/replay-many`, `sync/issue-merge` and `sync/conflict` compare issue files, code, refs and the exact replay map where it changes. The map names commits from the fork and tests also name the upstream commits. The conflict case leaves main unchanged on both calls. `tests/cli.rs:30687` and `30734` check note order and both directions of the `updated_at` choice. |
| D1: numbers | `sync/numbers` checks a blocked number that can move on a later pass; `sync/numbers-wait` checks refusal when no number can move. `sync/sub` checks a registry below the Git top. `tests/cli.rs:31314` checks that only non-hidden issue files in open and closed count, in both modes. |
| D1: checks and lock | `sync/forms`, `sync/checks`, `sync/checks-remote` and `sync/unix-lock` cover usage, registry paths, remote checks, checkout, dirty main, sessions, work left on main and failure to make a lock. `tests/cli.rs:30640`, `30835` and `31286` check dead locks, a live lock shared with shell `contribute`, and a live session. |
| D1: fault and retry | `tests/cli.rs:30948`, `31132`, `31170` and `31358` check worktree creation, pick, pick commit, map save, reset, number update, number commit, TERM and fetch failures. Checks include stdout and stderr, the main and upstream refs, temporary worktree and lock cleanup, the map left by a failed reset, and retry or refusal on the dirty files left by a failed commit. |
| D1: shell map reader | `tests/cli.rs:31226` changes the change ID so that shell `contribute` cannot find the pick by that ID. It checks the pick and its tree against the commit named in the Rust replay map. |
| D1: Git options | Checked `src/loop/sync.rs` against `v1.5.0:loop/bin/loop` (`locate`, `issue_prefix`, `fork_setup` and lines 9227-9664). Sync uses those forms: `worktree list --porcelain` without `-z`, `archive` for the upstream registry, the same fetch refspec and replay flags, and `read-tree`, `update-index --index-info`, `write-tree` and `commit-tree` with the same index use. The fetch and failed pick CLI tests check the merged Git streams. No older Git binary was run. |
| Done when 2, 4 and 10 | All goldens pass on Linux in shell and hand-off modes, and all CLI tests pass with the hand-off on. The recorded files use named commit tokens, not tokens in read order. The full gates are below. |
| Done when 3 | The stage did not change navigator or renamed commands. The full session-start table waits for stage 13. |
| Done when 1, 5-9 and 11 | No release, install or prompt changes. Package and install were not tested in this round. Native macOS and Windows runs and the open CI proof of round 29 D1 are not verified. |

Refusal evidence without a separate golden:

- The two missing-tool refusals use the common `need` check. There is no
  sync-specific missing `blt` or `git` recipe. The missing `jq` refusal is
  omitted under E1.
- The late fetch, worktree, pick, map, reset, update and commit faults use
  CLI tests. These let the real tool run until the named step. A failure
  in `git add` before the number commit uses the same refusal; that
  failure was not tested on its own.
- The filtered-index failure and the failure to read the replayed HEAD
  after a pick have no direct fault test. There is no Rust temporary
  pattern file or per-run map file to fail at the shell's file creation
  steps. Failure to save the lasting map is tested.
- No case checks symlinks in the upstream registry archive. Rust reads
  regular issue file entries; the shell extracts the archive before its
  file checks.

Mutants caught in scratch copies:

| Mutant | Test that fails |
| --- | --- |
| Remove only `--cherry-pick` from the replay list | `loop_sync_skips_an_upstream_patch_before_cherry_pick` |
| Do not filter paths for closed issues | `loop_sync_keeps_the_files_of_the_other_issue_in_a_shared_commit` |
| Pick the wrong merge side | `loop_sync_takes_the_owner_s_notes_on_an_issue_open_upstream` |
| Ignore an issue merge conflict | `loop_sync_stops_when_both_sides_changed_an_issue_in_a_way_it_cannot_merge` |
| Save the map after reset | `loop_sync_stops_when_the_replay_map_cannot_be_saved` |
| Ignore TERM | `loop_sync_ends_on_term_and_the_next_run_works` |
| Make one renumber pass | `sync/numbers` |
| Skip renumber when there are no new commits | The number change in the no-new path of the sync goldens |
| Ignore sessions | `loop_sync_stops_for_a_session_with_a_live_process` |
| Skip the work left on main check | `loop_sync_stops_for_work_that_would_stay_on_the_old_main` |
| Skip the checkout check | `loop_sync_and_contribute_stop_for_the_checkout_and_the_sessions` |

There is no separate mutant result for every refusal or each signal.

## Contract notes

None in the role header. No contract change.

## Checks run

- `cargo fmt --check` and `git diff --check`: pass.
- `cargo clippy --locked -q --all-targets -- -D warnings` and the same
  command with `--target x86_64-pc-windows-msvc`: pass.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: 535 tests
  passed in each run (13 `blt-loop`, 23 library, 473 CLI, 26 golden).
- No commit, push, CI run or install from the branch.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 9a450cc99b4fb1b0e2b76c290afa0a761385aa88 diff 9722569f3659 untracked 34229cb3acd9
