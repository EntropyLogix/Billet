# Handoff: B247, round 01

## Summary

Implemented shared navigator notes, per-project `shared` and `talk` settings, `shared:` address routing and prefixed output, per-project shared current chapters, atomic same-notebook and cross-notebook topic and chapter moves with journal recovery, the append-only shared channel with cursor locking and `inbox --wait` polling, `cruise` channel integration, help/usage/doc updates, and tests.

## Changes

- `src/loop/config.rs`: validate `navigator[ROOT].shared` (non-empty single-line path or `false`) and `talk` (`"ask"` or `"free"`), expose `SharedNotes`, `shared_notes`, `navigator_talk`, and print `Shared notes:` and `Talk:` in `config --show` using `~/` path shortening via `show_path`.
- `src/loop/navigate/channel.rs`: new module using canonical `Scope::notes` lock (never a separate lock file) and per-project cursor lock under `state_root()/blt-loop/navigator/channels/` keyed by canonical project root and canonical shared path; strict JSON record validation (exact 5 fields, strictly increasing positive `seq`, single-line UTF-8 fields, trailing newline) returning `ChannelError::Malformed` with a `Next:` repair line; atomic temp-file writes with `sync_data` and rename; `with_unread` writes and flushes output before advancing the cursor; lock-free `has_unread` and `wait_unread` release all locks while polling and retry when another reader wins the cursor race; atomic per-project shared current chapter state under `state_root()/blt-loop/navigator/shared-chapters/`.
- `src/loop/navigate/batch.rs`: added optional `Pair` metadata on transaction manifests and `Batch::commit_pair` with sorted lock order, single atomic commit point (`primary.active -> primary.done`), and crash-safe `recover_pair` rollback/forward-completion without lock inversion.
- `src/loop/navigate.rs`: address-position-only `route_request` (`find shared:` strips prefix from first word, later `shared:` words stay project-only, `find -- TEXT` stays project-only, project-only commands and text arguments stay unrouted); drop global loop-file lock (`nav.settings = None`) for non-settings commands so `inbox --wait` holds no loop-file, project-notes, shared-notes or cursor locks while polling; pause check runs after routing and only for project writes (CA2); missing/unreadable shared dir prints named refusal with `Next:` inside the shared section of start/load without aborting project start (CA1); hardened `canonical_allow_missing` (resolves `.`, `..`, symlinks including dangling targets), `nearest_existing_dir`, and `git_worktree` (checks `--show-toplevel` and `--is-inside-git-dir`); `shared DIR`, `shared --no`, and `talk ask|free` write atomically under the loop-file lock; `shared_command` prefixes `Next:` addresses including `move`, `brainstorm`, and `find`; `parse_topic`/`parse_thread` use `shared_current` for bare shared names; `git()` returns early when `self.shared` is true.
- `src/loop/navigate/edits.rs`: prefixed shared labels across chapter/topic/thread errors and logs; avoided touching `shared/current.md` on close/remove/relocate (updates per-project shared current instead); `move chapter` relocates brainstorm files (leaving `rename chapter` unchanged for existing test contract); replaced draft `move_cross_topic` and added `move_cross_chapter` with sorted canonical locking and recovery before reads, project-side pause check, decision-chain and `replaced_by` cross-notebook refusal, open-thread / outside-redirect / outbound-redirect cross-notebook refusal, ascending decision and thread renumbering, internal `replaced_by`/`chain`/`moved_to` rewriting, `Meta.thread_ids` owner removal/insertion, brainstorm relocation, `Batch::commit_pair`, and project-only `git()`.
- `src/loop/navigate/views.rs`: added `index_view` and prefixed shared addresses across `chapter_view`, `threads_view`, `state_words`, `close_words`, `find_row`, `closed_row`, `history_row`, `named_notes`, and shared brainstorm rows in `find`.
- `src/loop/navigate/brainstorm.rs`: used `shared_current` for bare shared labels, skipped pause check when `self.shared` is true, prefixed shared brainstorm output/errors/`Next:`, added `brainstorm_files_at`, `bytes_with_chapter`, and `renamed_file`.
- `src/loop/cruise.rs`: `wait_cruise` wakes on lock-free `channel::has_unread`, emits unread foreign messages via `channel::with_unread` before `finish_cruise_end` or `stdout.flush()` so the cursor advances only after complete output, and leaves output unchanged when `shared` is unset or `false`.
- `src/loop/help.rs`, `src/loop/text.rs`, `loop/roles/navigator.md`, `loop/README.md`: added `shared`, `shared --no`, `talk`, `say`, `say --allow`, `inbox [--wait]`, `find -- TEXT`, and `move chapter FROM TO`; fixed `usage_for` depth 3 for `navigate move chapter`; documented offering sharing only when notes exist and `shared` is missing, refusal via `--no`, information-only channel rule, `inbox --wait` permission, and cruise interview point 10 storing via `navigate talk`.
- `tests/cli.rs` and snapshots (`tests/snapshots/usage.json`, `tests/snapshots/loop/config/{forms,json-encoding,unix-profiles-diagnostics}/expected.json`, `tests/snapshots/loop/navigate/{place,start}/expected.json`): updated existing config/help/usage/prompt expectations and added 6 B247 test functions.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Shared attachment, refusal, missing/unreadable dir, `config --show`, `talk ask\|free`, `say --allow`, start/load compatibility (unset vs `false`) | `tests/cli.rs:75170` (`loop_navigator_shared_setup_refusal_config_and_compatibility`) — passed |
| Overlap checks (equality, containment, symlink, dangling symlink) on `shared` and `place`, Git-worktree refusal (project, other project, linked worktree, `.git`, missing subdir) | `tests/cli.rs:75170` (`loop_navigator_shared_setup_refusal_config_and_compatibility`) — passed |
| Address routing, `find shared:`, later `shared:` word project-only, `find -- TEXT`, per-project shared current chapters without `shared/current.md`, `shared:` prefixes, `close thread` `Next:` closing shared target, cross-notebook `move decision`/`move thread`/`rename chapter` refusals | `tests/cli.rs:75385` (`loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`) — passed |
| Cross-notebook topic and chapter moves, same-notebook `move chapter` with brainstorms preserving numbers/links/chains, decision and thread renumbering, link rewriting, chain refusal, open source thread refusal, closed moved-thread outbound redirect refusal, outside redirect refusal, `Meta.thread_ids` owner entries | `tests/cli.rs:75510` (`loop_navigator_cross_notebook_moves_renumber_check_links_owners_and_recover`) — passed |
| Concurrent `say` and `topic` edits, equal basenames distinct sender IDs, own-message skipping, cursor advancement, `inbox --wait` releasing notes/cursor/loop-file locks while polling, reader-race retry and lock release, failed output (broken pipe) leaving cursor unchanged, malformed records (bad JSON, non-monotonic `seq`, missing newline) with `Next:`, commit exclusion with `navigator_commit: on` | `tests/cli.rs:75723` (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`) — passed |
| `cruise` reading unread foreign messages and advancing cursor | `tests/cli.rs:76014` (`loop_navigator_cruise_reads_shared_channel_and_wakes`) — passed |
| `cruise` waking from an active wait when a new foreign message arrives | not verified (polling/wake code is in `src/loop/cruise.rs` `wait_cruise`; test covers queued unread message before `cruise` call) |
| Live `inbox --wait` termination while a second reader process races concurrently | not verified (test deterministically simulates the reader advancing the cursor under the notes lock while `wait` retries, then wakes on the next foreign message) |
| Two-notebook pair journal recovery (rollback on `primary.active` + `secondary.active`; forward cleanup on `primary.done` + `secondary.active`) | `tests/cli.rs:76063` (`loop_navigator_pair_journal_recovery_rolls_back_and_commits_forward`) — passed |
| Help, usage, role text, README, and snapshot updates | `tests/cli.rs` (`loop_help_prints_only_each_command_usage_without_writing`, `loop_shows_people_only_the_usage_forms`, `loop_navigator_has_no_notes_language_setting`, `loop_config_*`) and `tests/loop_prompts.rs` (23 passed) |
| No comments in added code | `git diff -- 'src/*.rs' 'tests/*.rs' \| rg '^\+\s*//'` -> none; `rg -n '^\s*//' src/loop/navigate/channel.rs` -> none |

## Contract notes

- CA1: done — `print_shared_start` in `src/loop/navigate.rs` emits the project section unchanged, then `\n--- shared notes ---\n\nshared notes are not readable.\nNext: blt-loop navigate shared DIR\n` on start and load without failing project work; tested in `tests/cli.rs:75170` (`loop_navigator_shared_setup_refusal_config_and_compatibility`).
- CA2: done — `navigate()` runs `check_pause` only after routing and only for project writes; shared edits, `use shared:CHAPTER`, and `say` succeed while paused, while project edits and cross-notebook topic/chapter moves are blocked; tested in `tests/cli.rs:75385` (`loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`).

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo test --locked -- --quiet`: lib 14 passed, bin `blt-loop` 80 passed, `tests/cli.rs` 894 passed (1 ignored). After updating `tests/snapshots/usage.json` to match `src/loop/text.rs`, `cargo test --locked --test loop_prompts rust_version_warning_skips_failed_and_internal_checks -- --quiet` passed (1 passed) and `cargo test --locked --test test_paths -- --quiet` passed (0 tests).
- `cargo +1.89 test --locked -- --quiet`: passed (exit 0; lib 14 passed, bin `blt-loop` 80 passed, `tests/cli.rs` 894 passed / 1 ignored, `tests/loop_prompts.rs` 23 passed, `tests/test_paths.rs` 0 tests).
- Release-only checks (`cargo clippy --target x86_64-pc-windows-msvc`, `cargo package --locked`): not run (not part of the README dev test gates).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b247
Branch: b247-share-navigator-notes-and-a-message-channel-between-projects
Fingerprint: HEAD da586d9b846cfa53ed25834b064d792d78bd98fd diff b268defac667 untracked 1b35184ed01e
