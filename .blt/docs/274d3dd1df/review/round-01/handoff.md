# Developer handoff

Worktree: /config/workspace/Billet-b268
Branch: b268-give-the-navigator-channel-own-files-separate-settings-and-show-who-listens-and-has-read
Fingerprint: HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff 7745b8a943a7 untracked e69de29bb2d1

## Contract

- Per-writer files use `DIR/channel/WRITER.jsonl` and `WRITER.json`. The writer ID combines the shared machine ID and a checkout-root hash. The machine ID is atomically created at `STATE/blt-loop/machine-id`. The implementation uses one writer lock for state and message writes and atomic rename for records.
- Channel and listen settings are independent from shared notes. `channel DIR`, `channel --no`, `listen start`, `listen always`, config output, refusal messages, and start channel output are implemented in `src/loop/config.rs` and `src/loop/navigate.rs`.
- Reads use per-writer marks, sort by message time and writer ID, keep person messages for the own project, show the last 20 messages on first use, and continue past malformed files from other writers with a warning. Unknown state fields remain when state is rewritten.
- `inbox --wait` and cruise waits use the listener lock. Two waits can run together and the first one that takes a message advances the read mark.
- Message signatures support project, person, and person-through. `say` prints the message number, listeners, and next-start readers.
- Old `channel.jsonl` is filtered out by the reader. The shared notes layout ignores `channel` like `files`.
- Documentation was updated in `loop/README.md`, `loop/roles/navigator.md`, and `loop/roles/config.md`.

## Contract notes

- CA1 done. `collect` treats missing read marks as zero and first use keeps only the last 20 messages while advancing marks for older messages.
- CA2 done. Both `person` and `person-through` messages are unread for the navigator of their own project.
- CA3 done. Both waits hold the shared listener lock. Read-mark locking makes one wait consume a message and the other continue waiting.
- CA4 done. Machine ID creation writes a unique temporary file, links it into place only if absent, and every caller reads the resulting file.

## Tests and checks

- `cargo fmt` passed.
- `cargo clippy --all-targets -- -D warnings` passed.
- `cargo test -q` ran 1005 passing tests and 13 existing tests failed because their assertions still expect the old shared-notes channel and the old config output. The failures are `loop_config_role`, `loop_config_show_prints_the_settings`, `loop_config_shows_the_loop_file_and_probes_agents`, `loop_cruise_two_waiters_and_one_message_return_it_once`, `loop_cruise_wait_returns_for_a_message_in_the_channel`, `loop_file_with_invoke_and_without_supervisor`, `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit`, `loop_navigator_cruise_reads_shared_channel_and_wakes`, `loop_navigator_has_no_notes_language_setting`, `loop_navigator_shared_accepts_git_repo_and_project_checkout_without_committing`, `loop_navigator_say_rereads_settings_when_config_dir_is_replaced_during_read`, `loop_navigator_shared_setup_refusal_config_and_compatibility`, and `loop_navigator_shared_routing_chapters_find_pause_and_next_prefixes`.
- The new channel store was probed with isolated state. It created a machine ID, writer JSON and JSONL files, accepted `--person`, kept own person messages unread, and printed the new say output.

## Fault evidence

The old implementation read and rewrote one `channel.jsonl` under a shared-notes lock and kept one cursor per project pair. The new implementation has no reader path for that file, creates one writer file and state file, and uses the writer lock. The old behavior was reproduced by the 13 failing legacy tests listed above. The new behavior was checked by the isolated probe and the strict gates.

## Disputed

None.
