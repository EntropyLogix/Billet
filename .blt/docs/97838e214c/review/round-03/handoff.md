# Handoff: B247, round 03

## Summary

Fixed D1 from round 02. `find` now removes the project escape `--` only when
the following search text starts with `shared:`. Shared routing keeps a
literal leading `--`, and shared `Next:` commands prefix that argument so the
command can run again. Added regression cases for shared and project searches
whose text starts with `--`, including shortened `Next:` commands and full
reruns.

## Changes

- `src/loop/navigate.rs:150-154` prefixes the first `find` argument in a
  shared `Next:` command even when it is `--`.
- `src/loop/navigate.rs:2778-2786` strips the project escape only when the
  navigator is in project notes and the joined text after it starts with
  `shared:`. Shared routed arguments remain literal.
- `tests/cli.rs:75520-75750`
  (`loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`)
  covers shared `find shared:-- foo`, shared `find shared:--`, shared full
  reruns, project `find -- marker`, project `find --`, project full reruns,
  and the existing `find -- shared:literal` escape.
- `src/loop/navigate/channel.rs` remains an untracked product file from the
  B247 implementation and is included in the handoff code.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 shared literal search | Before the fix, `cargo test --locked --test cli loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes -- --exact --nocapture` failed at `tests/cli.rs:75717`; output contained both `dash -- foo shared text` and `plain foo`, proving the parser searched for `foo`. After the fix the same test passed. |
| D1 shared exact `--` and `Next:` | The regression test closes the shared decision, checks `Next: blt-loop navigate find shared:-- --full`, runs it, and finds the full `dash -- foo shared text` record. |
| D1 project literal `--` | The regression test checks `find -- marker`, its quoted runnable `Next: blt-loop navigate find '-- marker' --full`, `find --`, and both full reruns. |
| D1 project escape compatibility | The same test keeps `find -- shared:literal` as a project search and runs its `Next:` command. |
| Shared notebook, settings, refusal and output behavior | Round-02 test `loop_navigator_shared_setup_refusal_config_and_compatibility` covers attachment, refusal, config display, missing and corrupt directories, start/load output and project compatibility. The full stable and MSRV suites pass. |
| Address routing and pause behavior | Round-02 test `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes` covers shared addresses, project escape routing, pause behavior, and prefixed shared `Next:` commands. |
| Cross-notebook moves | Round-02 test `loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover` covers numbering, links, decision chains, thread owners, redirects, refusal and recovery. |
| Channel, cursors and cruise | Round-02 tests `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` and `loop_navigator_cruise_reads_shared_channel_and_wakes` cover readers, wait races, malformed records, cursor advancement, wake-up and ended runs. |
| Atomicity and recovery | Round-02 test `loop_navigator_pair_journal_recovery_rolls_back_and_commits_forward` covers rollback and forward recovery for both lock orders. |
| Documentation and compatibility | `cargo fmt --all -- --check`, clippy and both full test suites passed. |

## Contract notes

- CA1: done. Round-02 setup and compatibility tests verify project start/load
  output plus named shared-directory refusal and repair `Next:` output.
- CA2: done. Round-02 routing test verifies project pause blocks project
  edits while shared edits and channel writes continue, and cross-notebook
  project-side edits remain blocked.

## Checks run

- `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets -- -D warnings` passed.
- `cargo test --locked -- --quiet` passed: 14 library tests, 80 loop tests,
  894 CLI tests passed with 1 ignored, 23 prompt tests and no doc-test
  failures.
- `cargo +1.89 test --locked -- --quiet` passed with the same test counts.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b247
Branch: b247-share-navigator-notes-and-a-message-channel-between-projects
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff 24054568fff8 untracked 1b35184ed01e
