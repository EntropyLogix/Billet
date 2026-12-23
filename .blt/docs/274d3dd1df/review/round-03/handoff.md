# Handoff: B268, round 03

## Summary

Fixed all round-02 decision items (D1-D18), rebuilt `src/loop/navigate/channel.rs` around one `with_read` / `read_snapshot` path, restored deleted valid CLI checks, added focused tests for the `Done when` cases and cross-platform unit tests, updated docs/help/snapshots, fixed the pre-existing Windows `#[cfg(unix)]` test attribute, and verified 15 mutants are killed.

## Changes

- `src/loop/navigate/channel.rs`: added `is_valid_writer_id` (ignores non-writer names and prevents short-name panics), POSIX `gethostname` on Unix and `COMPUTERNAME` on Windows, non-empty machine ID validation, `display_names` shortest prefix >= 3 and full writer ID fallback for identical hashes (bad state falls back to writer ID), `first_read` marker so `say` and `navigate channel` do not consume the first-use 20-message limit, own `person` selection only (own `person-through` and `project` excluded), single `read_snapshot` returning `messages`, `older`, `warnings`, `writers`, and `other_writers`, `with_read` holding the writer lock across `emit` and committing `read`/`first_read`/`seen` only when `emit` returns `Ok((true, _))`, `begin_listen` writing `seen` before locking `.listen` and returning `ListenGuard` that updates `seen` on drop, `listening_now` without creating `.listen` files, `say_recipients` partitioning listeners from non-listeners, and 3 cross-platform unit tests.
- `src/loop/navigate.rs`: removed `shared_dir_for_root` and removed channel reads/`--- shared messages ---` from `print_shared_start`; moved `print_channel_start` into `print_start` so `start` and `load` share the exact channel path; wrote `--- channel ---` via `with_read` with `Writers:` excluding own writer and `Listen: always` choosing `cruise --wait` during an active cruise run; returned `Unavailable` in `channel_dir_for_root` when a configured directory is missing or unreadable; wrote `older` inside `emit` in `inbox`; printed warnings from `writer_status` to stderr.
- `src/loop/cruise.rs`: changed `ended_run_read` to use `channel_dir_for_root`, updated `emit_shared` to use `with_read` (printing `older` when > 0 and committing only on `Printed::Done(_)`), and held `channel::begin_listen` in `wait_for_reason`, `wait_cruise`, and `read_ended_run`.
- `src/loop/config.rs`: added `navigator_listen_set` and changed unset `config --show` output to `Listen: start (not set)`.
- `src/loop/help.rs`, `src/loop/text.rs`, `loop/README.md`, `loop/roles/navigator.md`, `tests/snapshots/**`: added `blt-loop navigate channel` and `blt-loop navigate say --person TEXT`, removed stale shared-inbox wording, and added the item-9 no-proof / own-session rule in Basic English.
- `tests/cli.rs`: added `#[cfg(unix)]` on `loop_local_file_blt_check_and_git_rules`, updated `Listen: start (not set)` and `navigate channel` / `say --person TEXT` expectations, updated shared-only load/start assertions, restored deleted valid checks (including `talk is ask` refusal with `CLAUDECODE=1`), made unknown state field check deterministic, and added 9 focused tests covering `Done when`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 / gate-1: shared notes never act as channel; nothing written when unset; ended cruise uses channel | `tests/cli.rs:84160` (`loop_navigator_channel_shared_isolation_and_load`), `tests/cli.rs:84758` (`loop_navigator_cruise_channel_separate_listen_and_two_waits`), `tests/cli.rs:80848`, `tests/cli.rs:82792`, `tests/cli.rs:82880`. Mutant killed: `ended_run_read` returning `Unset` fails `loop_navigator_cruise_channel_separate_listen_and_two_waits` (exit 101). |
| D2 / gate-2: own `person, through` not shown; own `person` shown; other sees `person, through` | `tests/cli.rs:84474` (`loop_navigator_channel_signatures_and_order`), `src/loop/navigate/channel.rs:980`. Mutant killed: selecting own `person-through` fails `loop_navigator_channel_signatures_and_order` (exit 101). |
| D3 / gate-3: `load` reads and prints `--- channel ---`, marks read, sets `seen`, prints `Listen: always` | `tests/cli.rs:84160` (`loop_navigator_channel_shared_isolation_and_load`), `tests/cli.rs:80848`. Mutant killed: skipping `print_channel_start` in `print_start` fails `loop_navigator_channel_shared_isolation_and_load` (exit 101). |
| D4 / gate-4: read marks saved only after output write succeeds | `tests/cli.rs:84615` (`loop_navigator_channel_broken_pipe_preserves_marks`: `inbox`, `inbox --wait`, `start`, `load`). Mutant killed: writing read marks before `emit` fails `loop_navigator_channel_broken_pipe_preserves_marks` (exit 101). |
| D5 / gate-5: ignore non-writer names; short names never panic | `tests/cli.rs:84420` (`loop_navigator_channel_names_stray_files_and_hostname`), `src/loop/navigate/channel.rs:916,980`. Mutant killed: accepting any stem except `channel` fails `loop_navigator_channel_names_stray_files_and_hostname` (exit 101). |
| D6 / gate-6: shortest distinguishing hash prefix >= 3 and distinct IDs on identical hash | `tests/cli.rs:84420`, `tests/cli.rs:84347` (`machine-id` removal keeps old and new writers distinct), `src/loop/navigate/channel.rs:916`. Mutant killed: fixing prefix loop to `3..=3` fails `loop_navigator_channel_names_stray_files_and_hostname` (exit 101). |
| D7 / gate-7: machine name from OS host name (Unix `gethostname`, Windows `COMPUTERNAME`) | `tests/cli.rs:84420` (`env_remove("HOSTNAME")`, checked immediately after `say`), `src/loop/navigate/channel.rs:973`. Mutant killed: reading `HOSTNAME` fails `loop_navigator_channel_names_stray_files_and_hostname` (exit 101). |
| D8 / gate-8: first-use 20-message rule applies after `say` or list command | `tests/cli.rs:84542` (`loop_navigator_channel_first_use_twenty_and_later_writer`: `channel`-first, `say`-first, `start`-first, empty-first, later writer). Mutant killed: `fresh = !own_state.exists` fails `loop_navigator_channel_first_use_twenty_and_later_writer` (exit 101). |
| D9 / gate-9: `navigate channel` list emits bad-line warnings naming file and line | `tests/cli.rs:83748` (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`: asserts `Warning: PATH line N:` on stderr for list and inbox, plus broken state warning). Mutant killed: suppressing `warnings` in `navigate.rs` fails this test (exit 101). |
| D10 / gate-10: `Listen: always` prints `cruise --wait` when cruise run is active, `inbox --wait` otherwise | `tests/cli.rs:84758` (`loop_navigator_cruise_channel_separate_listen_and_two_waits`, checks both `start` and `load`). Mutant killed: forcing `false && cruise_active` fails this test (exit 101). |
| D11 / gate-11: `Done when` test suite | `tests/cli.rs:83748` (concurrency 12 `say`s 1..7, parallel topics, no-commit, fake git, wait locks, race, old files, broken files), `84160` (shared isolation, load, `Writers:`), `84246` (3 projects, settings alone/together, `config --show`, overlap & DIR refusals, start line), `84347` (6 concurrent first commands -> 1 `machine-id`, removal), `84420` (stray/short names, `3f9a`/`3f9b`, other machine, solo, hostname), `84474` (3 signatures, `--allow`, `say` output, older-time-late order), `84542` (first-use > 20, empty-first, later writer), `84615` (broken pipe), `84654` (`listen` lock end/kill, `always` `Next:`, two `inbox --wait`), `84758` (separate dirs, `cruise --wait` active/kill/ended, `inbox --wait` + `cruise --wait`, non-wait ended cruise), `src/loop/navigate/channel.rs:916-1067` (cross-platform unit tests). |
| D12 / gate-12: restored deleted valid checks | `tests/cli.rs:80848` (navigator `talk is ask` refusal with `CLAUDECODE=1` and `Next: blt-loop navigate say --allow`), `tests/cli.rs:83748` (no-commit with `navigator_commit: "on"`, fake git, clean repos, 8 parallel topics, 12 concurrent `say`s, wait lock checks, competing-reader race, immediate unread `inbox --wait`, invalid `say` text for `say`/`--allow`/`--person`, old `channel.jsonl` and old `channels/` dir untouched), `tests/cli.rs:84615` (broken pipe). |
| D13 / gate-13: deterministic unknown state field check | `tests/cli.rs:83748` (targets `find_writer_jsonl(&channel_dir, "from A one").with_extension("json")` and also tests unknown JSONL field preserved byte-for-byte). Mutant killed: stripping unknown keys in `write_state` fails this test (exit 101). |
| D14 / gate-14: README, navigator role text, help, usage forms, snapshots | `loop/README.md:833-863`, `loop/roles/navigator.md:26-48`, `src/loop/help.rs:35,175,190`, `src/loop/text.rs:99,106`, `tests/snapshots/usage.json`, `tests/snapshots/loop/navigate/{place,start}/expected.json`, `tests/cli.rs:32796`. Verified by `cargo test --locked --test loop_prompts` (23 passed) and `loop_shows_people_only_the_usage_forms`. |
| D15 / gate-15: start/load `Writers:` excludes own writer; list keeps `(you)` | `tests/cli.rs:84160` (creates own writer before `load`, checks `Writers:` has `other-iso` and neither `(you)` nor own project name, while `navigate channel` has `(you)`). Mutant killed: pushing own writer to `other_writers` fails `loop_navigator_channel_shared_isolation_and_load` (exit 101). |
| D16 / gate-16: `Listen: start (not set)` when missing | `tests/cli.rs:84246`, `tests/snapshots/loop/config/**`, `tests/cli.rs` config assertions. Mutant killed: omitting `(not set)` fails `loop_navigator_channel_settings_refusals_and_start_line` (exit 101). |
| D17 / gate-17: cruise waits update `seen` and hold listen lock including ended-run wait | `tests/cli.rs:84758` (active `cruise --wait` checks `seen` and `listens now`, kill clears `listens now`; ended-run `cruise --wait` holds `cruise.end.lock`, checks `seen` and `listens now`, releases lock and verifies clear). Mutants killed: skipping `touch_seen` in `begin_listen` and skipping `begin_listen` in `read_ended_run` both fail this test (exit 101). |
| D18 / gate-18: Windows clippy check | `tests/cli.rs:80074` (`#[cfg(unix)]` added to `loop_local_file_blt_check_and_git_rules`). `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` passed (exit 0). |

## Contract notes

- CA1 done. Missing `read[W]` defaults to `0`; first message-reading command shows the last 20 messages and `N older messages not shown`, marks skipped and shown messages read, and sets `first_read: true`, even if `say` or `navigate channel` ran first (`tests/cli.rs:84542`).
- CA2 done per item 9 and the navigator notes (2026-12-23 07:34:30 UTC, 07:58:54 UTC). Own `person` messages are selected as unread for the project's navigator; own `person, through` and own `project` messages are not shown to itself (`tests/cli.rs:84474`, `src/loop/navigate/channel.rs:980`).
- CA3 done. Two waits of one writer may hold the shared `.listen` lock; `with_read` holds the writer lock across `emit` and advances marks only on success so one wait receives each message once while the other keeps waiting (`tests/cli.rs:84654`, `tests/cli.rs:84758`, `tests/cli.rs:86490`).
- CA4 done. `machine-id` is created in a temp file, synced, hard-linked atomically (ignoring `AlreadyExists`), and read back; 6 concurrent first commands share one ID (`tests/cli.rs:84347`).

## Checks run

- `cargo fmt --all -- --check`: passed (exit 0, after final edit).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0, after final edit).
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: passed (exit 0, after final edit).
- `cargo test --locked -q` (before the final `tests/snapshots/loop/navigate/place/expected.json` line update and the 3 test-only assertion updates): 14 `blt` unit tests passed, 0 `blt` doc/other tests, 121 `blt-loop` unit tests passed, 1027 CLI tests passed (1 ignored), 22/23 `loop_prompts` passed (`navigate/place` failed on missing `channel | ` in usage string, fixed next).
- `cargo test --locked --test loop_prompts`: passed (23 passed, 0 failed, after `place/expected.json` fix).
- `cargo test --locked --test cli loop_navigator_channel_names_stray_files_and_hostname`: passed (1 passed, after final edit to that test).
- `cargo test --locked --test cli loop_navigator_channel_shared_isolation_and_load`: passed (1 passed, after final edit to that test).
- `cargo test --locked --test cli loop_navigator_cruise_channel_separate_listen_and_two_waits`: passed (1 passed, after final edit to that test).
- No-comment check (`git diff -- src/ | grep -n '^+.*//'`): no output.
- Mutant checks run in temporary copy under `/config/workspace/Billet/tmp/` (deleted after run): all 15 mutants killed (`gate-1`, `gate-2`, `gate-3`, `gate-4`, `gate-5`, `gate-6`, `gate-7`, `gate-8`, `gate-9`, `gate-10`, `gate-13`, `gate-15`, `gate-16`, `gate-17`, `gate-17b`).
- Not verified on this Linux host: macOS and Windows runtime execution (Windows clippy passed; cross-platform unit tests run inside `src/loop/navigate/channel.rs`).

## Disputed

None.

## Unrelated problems recorded

None. (`tests/cli.rs:80075` missing `#[cfg(unix)]` from `main` was fixed here per the round-03 dev note.)

Worktree: /config/workspace/Billet-b268
Branch: b268-give-the-navigator-channel-own-files-separate-settings-and-show-who-listens-and-has-read
Fingerprint: HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff aa898b2b7ed9 untracked e69de29bb2d1