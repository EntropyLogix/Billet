# Handoff: B226, round 06

## Summary

Fixed D1, D2 and D3 from round 05 in the worktree (finished the round 06 code already there, removed a `stop-shown.loop-old` leak on replacement, tightened the D1 replacement test, ran `cargo fmt`, proved each new test fails without its fix, and passed all gates).

## Changes

- **D1 (`src/loop/cruise.rs:1640-1746`, `src/loop/engine.rs:815-817,1300-1302,1366-1377`)**: A replacement start now holds one `end` lock from `lock_cruise_end_for_replace` through precheck, `cruise_end_with_lock`, output (`write_cruise_end_output`), `publish_writes`, `record_shown_aside`, and `drop_aside`. It releases `events.guard` right after reading the old end so lock order stays `end.lock` -> `events.guard` and `end.lock` -> `queue.guard` (matching `driver.rs:303-325`). Failed output stops before any write and leaves the old end live; failed publish rolls back and restores the old end; signals run only after publish and lock release. Added `fs::remove_file(&shown_aside)` at `src/loop/cruise.rs:1727-1731` because `record_shown_aside` creates `stop-shown.loop-old` when `stop-shown` did not exist before `publish_writes`, so `drop_aside(&moved)` did not remove it.
- **D2 (`src/loop/cruise.rs:475-499,1398-1404,1505-1507`)**: `attempt` reads `seen_run_id = engine::read_run_id(paths)` before `paths.end.is_file()` and passes `seen_run_id.as_deref()` to `ended_run_read` (both no-ID and closed-only paths). When the old run is gone, `take_cruise_end` sees a different ID (or `Some(new)` vs `None`), prints only `Next: none\n`, emits no bell, and leaves the new run alone.
- **D3 (`src/loop/cruise.rs:802-821,873-895`)**: `running_run` reads `queue`, `settings`, `default.table`, and `roles` in one `engine::in_run` and `engine::with_queue_lock` call, then checks `run_still_live` before refusing on a missing default or an invalid saved default table.
- **Tests (`tests/cli.rs`)**: Kept the five round 06 tests, tightened `loop_cruise_replacement_prints_each_old_end_once` (`tests/cli.rs:72111-72277`) to prepare and launch C's next role (`dev`) and verify C's `settings`, `run-id`, and `roles`, and added `!cruise_dir(&s).join("stop-shown.loop-old").exists()` to `loop_cruise_restart_collects_new_stops_in_one_signal` (`tests/cli.rs:23534-23537`).
- **Formatting**: Ran `cargo fmt --all` on `src/loop/cruise.rs` and `tests/cli.rs`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 case group: replacement end held under one end lock across output, publish, and cleanup; second replacement waits; C queue/settings/next role intact | `tests/cli.rs:72111-72277` (`loop_cruise_replacement_prints_each_old_end_once`): checks A's `end` and `run-id` stay intact before output, `stop B` refuses, A and B each print `Run ended:` once with one bell (`b"\x07"`), C has `queue == third\n`, `settings` (`profile=one`, `default_set=1`), matching `run-id`, `roles` (`dev\tclaude\tm-a\tlow\n`), no `.loop-old` files, and `dev claude third` starts. |
| D1 case group: failed output leaves old end readable | `tests/cli.rs:72281-72340` (`loop_cruise_replacement_output_failure_keeps_the_old_end`): writes stdout to `/dev/full`, checks exit != 0, all 9 cruise files unchanged, no `new` `run` file, no `.loop-old` files, and next reader reads A's end once. |
| D1 case group: unread stop replacement cleans `stop-shown.loop-old` | `tests/cli.rs:23490-23540` (`loop_cruise_restart_collects_new_stops_in_one_signal`): checks both bells (`b"\x07\x07"`) and `!cruise_dir(&s).join("stop-shown.loop-old").exists()`. |
| D1 case group: failed publish keeps old end | `tests/cli.rs:72031-72107` (`loop_cruise_failed_new_start_keeps_old_run_and_events`): blocks `publish_writes`, checks `end`, `events`, `events.offset`, `settings`, `queue` unchanged and retry succeeds. |
| D2 case group: no-ID reader bound to the run ID it saw | `tests/cli.rs:23106-23171` (`loop_cruise_no_id_reader_keeps_the_end_it_saw`): pauses at `BLT_LOOP_TEST_END_CHECK_GATE`, reads and removes A, starts and ends B, resumes old reader; checks exit 0, empty stderr, stdout `"Next: none\n"`, B's `end` stays, and B's own reader prints B's end with bell `b"\x07"`. |
| D3 case group: add with no default replaced by run with default | `tests/cli.rs:72547-72602` (`loop_cruise_waiting_add_replans_with_the_replacement_default`): pauses at `BLT_LOOP_TEST_ADD_SETTINGS_GATE`, replaces run with default `two`, checks add replans and adds with `dev\tcodex\tm-b\tlow\n` and replacement `run-id`. |
| D3 case group: add with default replaced by run with no default | `tests/cli.rs:72606-72658` (`loop_cruise_waiting_add_lists_profiles_of_the_replacement_run`): pauses at `BLT_LOOP_TEST_ADD_SETTINGS_GATE`, replaces run with no default, checks exit 2, stderr lists `profiles: one, two` (not invalid saved default roles), queue unchanged, no `run` file written for the refused issue. |
| Mutant proof D1 (`stop-shown.loop-old` cleanup removed) | Ran `loop_cruise_restart_collects_new_stops_in_one_signal` before the fix: failed at `tests/cli.rs:23534:5: stop-shown.loop-old left behind`. |
| Mutant proof D1 (old end output moved after `publish_writes` and `drop(old_end)`) | Both failed: `loop_cruise_replacement_output_failure_keeps_the_old_end` panicked at `tests/cli.rs:72303:46` (`end` missing); `loop_cruise_replacement_prints_each_old_end_once` panicked at `tests/cli.rs:72146:5` (`run-id` changed before output gate). |
| Mutant proof D2 (`read_run_id` moved after `BLT_LOOP_TEST_END_CHECK_GATE`) | `loop_cruise_no_id_reader_keeps_the_end_it_saw` failed at `tests/cli.rs:23148:5: old reader signal: [7]`. |
| Mutant proof D3 (no `default.table`/`roles` inside `in_run` and no `run_still_live` on invalid table, matching round 05) | `loop_cruise_waiting_add_lists_profiles_of_the_replacement_run` failed at `tests/cli.rs:72626:5: blt-loop: the saved default roles of the run are not valid; no issue is added.` Keeping `default.table`/`roles` inside `in_run` and dropping only `run_still_live` on invalid table still passed. |
| Mutant proof D3 (`run_still_live` removed on missing default) | `loop_cruise_waiting_add_replans_with_the_replacement_default` failed at `tests/cli.rs:72570:5: add failed: blt-loop: --profile: no default profile for the agent; profiles: one, two`. |

Note on mutant checks: panic lines above are from right before `cargo fmt --all` (which shifted a few lines in `tests/cli.rs`). The temporary backup `tmp/cruise.rs.clean` was restored after each check, SHA-256 matched (`659426ff9244295c141ff88fefa2ac1da836a6a7e1a11bc2c92ebeaabd2a1336`), and `tmp/cruise.rs.clean` was removed. Pre-existing files in `tmp/` from earlier rounds were left untouched.

## Contract notes

None in the header.

## Checks run

- `cargo test --locked --offline --test cli -- loop_cruise_restart_collects_new_stops_in_one_signal loop_cruise_no_id_reader_keeps_the_end_it_saw loop_cruise_replacement_prints_each_old_end_once loop_cruise_replacement_output_failure_keeps_the_old_end loop_cruise_waiting_add_replans_with_the_replacement_default loop_cruise_waiting_add_lists_profiles_of_the_replacement_run`: exit 0 (`6 passed; 0 failed`).
- `cargo fmt --all`: exit 0.
- `git diff --check`: exit 0.
- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --offline --all-targets --quiet -- -D warnings`: exit 0.
- `cargo test --locked --offline --quiet`: exit 0 (`14`, `0`, `78`, `874` with `1 ignored`, `23`, `0`, `0` passed).
- `cargo clippy --locked --offline --all-targets --target x86_64-pc-windows-msvc --quiet -- -D warnings`: exit 0.
- `cargo +1.89 test --locked --offline --quiet`: exit 0 (`14`, `0`, `78`, `874` with `1 ignored`, `23`, `0`, `0` passed).

## Disputed

None.

## Unrelated problems recorded

None. `lead-4` stays outside B226 as decided in round 05.

Worktree: /config/workspace/Billet-b226
Branch: b226-choose-agents-for-each-issue-in-cruise-named-agents-and-role
Fingerprint: HEAD 37317ee2f9d2db971b4952f57056a8f1b8bcf3c4 diff 8963d1e1d9df untracked e69de29bb2d1
Change: 480b552535101c1d0d2f7d14bd62b5f59ca624d3
Change base: 37317ee2f9d2db971b4952f57056a8f1b8bcf3c4
Change tree: 70738c323fcdcd9aab91d7ee4c97c88860ec5d92
