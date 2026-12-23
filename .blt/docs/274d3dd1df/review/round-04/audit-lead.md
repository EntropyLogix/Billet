# Audit: B268, round 04 (lead)

## Verdict

changes needed

## Code state

`blt-loop audit B268`: `Code: matches the handoff (HEAD 8fd4aff378390c62092afa0aaba31b2fad8c700c diff 5d9f7d491db6 untracked e69de29bb2d1)`. All work is not committed in the worktree (16 changed files). I changed nothing in the worktree; probes and mutants ran in copies under `/tmp/tmp.nay8pOWZRb/`.

## Findings

### lead-1 (P2) `cruise` and `cruise --wait` refuse with no `Next:` line on a bad own state or a bad machine ID

- Kind: forced failure
- Where: `src/loop/cruise.rs:776-779` (`wait_for_reason`), `src/loop/cruise.rs:894-897` (`wait_cruise`), `src/loop/cruise.rs:1305-1308` (`read_ended_run` with `--wait`): `begin_listen(...).map_err(|error| io::Error::other(error.message()))?`.
- Problem: case group "a channel error from `begin_listen` on the cruise wait paths". `map_err` keeps only `error.message()` and drops `error.next()`, and the `?` ends the whole command. So the cruise output (events, stops, `Next:`) is not printed at all, and the refusal has no `Next:` line. Decision D4 of round 03 asks that commands that need the state refuse with a `Next:` line, as `say` does; `inbox --wait` does this (`channel_failed`), the cruise paths do not. Cases on this path: (a) bad own `WRITER.json` (`ChannelError::Malformed`), (b) bad `machine-id` file (`ChannelError::BadMachineId`, decision D7), each in `cruise` attached to a run, `cruise --wait`, and `cruise --wait` after the run ended. `emit_shared` already has an error section with `error.next()` for the same errors (`src/loop/cruise.rs:1117-1129`), so cruise can show the error and go on.
- Reproduce: probe test in a copy of the repository (`wait_setup` harness): set `channel`, `say init`, start `navigate cruise ID` with `CRUISE_GATE=dev`, write `{broken` into the own `WRITER.json`, then run `navigate cruise --wait --wake off`, `navigate inbox --wait` and `navigate cruise`. Result: `cruise --wait` code 2, stdout empty, stderr `blt-loop: the channel file .../channel/linux-14e.4f0b23.json has a bad record (...)` and no `Next:`; `cruise` the same; `inbox --wait` code 2 with `Next: check or fix .../linux-14e.4f0b23.json`.
- Expected: on these paths a channel error does not hide the cruise output: cruise prints its events and its own `Next:` line, and the channel error with its `Next:` line (as `emit_shared` does), or, if the command refuses, the refusal has the `Next:` line of the error. The own state stays byte for byte. A test covers a bad own state and a bad `machine-id` for `cruise --wait`.

### lead-2 (P3) The refusal for a bad own state repeats the warning inside the error

- Kind: forced failure
- Where: `src/loop/navigate/channel.rs:459-469` (`check_own_state` puts `state.warning` into `Malformed`), `src/loop/navigate/channel.rs:67-71` (message text).
- Problem: with a bad own `WRITER.json`, stderr has `Warning: P has a bad state` and then `blt-loop: the channel file P has a bad record (Warning: P has a bad state).` The path shows three times and a `Warning:` text is inside an error. Agents read this text (AGENTS.md: few tokens, one meaning).
- Reproduce: probe with own `HOME`, `XDG_CONFIG_HOME`, `XDG_STATE_HOME`: two projects with one channel, `say` from both, `printf '{broken' >` the own `WRITER.json`, then `blt-loop navigate` (start). Output: the two lines above, then `Next: check or fix P`.
- Expected: one warning line or one error line that names the file once, with the reason, then `Next:`.

## Verified claims

Gates (run by me after the handoff, code as in `Code:`):
- `cargo fmt --check`: ok. `cargo clippy --locked -q --all-targets -- -D warnings`: ok. `cargo clippy --locked -q --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: ok.
- `cargo test --locked -q`: all pass (unit 14, 123, 1033 with 1 ignored, cli 23; 0 failed).

Items of the round-03 decision:
- D1: `loop_navigator_cruise_channel_separate_listen_and_two_waits` 10 of 10 alone (4.5-5.2 s each), and 5 of 5 more while the mutant builds ran (load average 7-11 on 22 CPUs). Done.
- D2: probe (two projects): A says, B has not read: A's list and A's start show `Beta: ..., 1 not read`; after B's `inbox`: `read all`. B's own `person` message: B's list shows `Beta (you): ..., 1 not read`, after B's `inbox` `read all`. One count in `read_snapshot` (`unread_count`), used by the list, `Writers:` and `say_recipients` (code read). Done.
- D3: code read: `run_read_at` calls `emit` under the read lock only (`read.lock`); the writer lock (`lock`) is taken after output, only to write the state; `touch_seen_at`, `say_as_at`, `begin_listen` and the guard drop take only the writer lock. Cruise takes the channel read lock before the end lock in `take_end_with_channel_lock`; the other cruise paths take the read lock in `emit_shared` before `finish_out`. `wait_unread` prints warnings after the lock is gone, once each. Done.
- D4: test `loop_navigator_channel_bad_own_state_and_unreadable_jsonl` passes; probe: `say`, `inbox`, start refuse with `Next:`, the bad file stays. Not done on the cruise paths: lead-1. Start with a bad own state prints the start text and then refuses with exit 2; this is the D4 rule (start reads and marks), so not a finding.
- D5: test `loop_navigator_channel_empty_first_say_list_and_wait` passes; code: `should_mark_first_read` in `say_as_at` and `touch_seen_at` (list, waits, start of listen), `run_read_at` sets `first_read` on commit. Done.
- D6: test `loop_navigator_channel_dir_validation_and_place_overlap` passes; probe: `channel DIR` with a new DIR made `DIR/channel/`. Done.
- D7: unit test `new_machine_ids_are_valid_alnum_and_parse_message_checks_by` and test `loop_navigator_channel_bad_machine_id_and_bad_by` pass; probe machine IDs `linux-nqp`, `linux-14e`. Done (cruise path: lead-1).
- D8: `store_works_cross_platform_with_explicit_paths` has no `cfg(unix)` and the Windows clippy check passes. Done.
- D9: `rename topic [CHAPTER.]TOPIC NEW` in `src/loop/help.rs:35`, `:380`, `src/loop/text.rs:142` and the snapshot. Done.
- D10: `format_messages` puts the line first; unit test `src/loop/navigate/channel.rs:1286`; used by `inbox` and `inbox --wait`. Done.
- Contract notes CA1-CA4: the handoff says done in earlier rounds, no change; the code paths of CA1 (missing mark is 0: `unwrap_or(0)`), CA3 (one wait takes a message under `read.lock`), CA4 (`create_new` temp file and `hard_link`) are as before. No finding.

Mutants (copy of the repository in `/tmp/tmp.nay8pOWZRb/b268mut`, only the named tests run):
- M1 (D2) `unread_count` does not count the own `person` messages: killed by unit test `temp_store_round_trip_filters_orders_warns_and_preserves_unknown` (`channel.rs:1283`); the CLI test `loop_navigator_channel_sender_and_reverse_read_counts` alone does not see it.
- M2 (D3) `wait_unread` prints all warnings at each poll: killed (`tests/cli.rs:85203`).
- M3 (D3) writer lock held during output in `run_read_at`: killed, but only by a hang: `say` blocks and the test never reaches its 3 s check (stopped by my 600 s limit). Not a finding; a later test could run `say` with a time limit.
- M4 (D4) `touch_seen_at` writes over a bad own state: killed (`tests/cli.rs:85239`).
- M5 (D4) unreadable `.jsonl` does not change `read all`: killed (`tests/cli.rs:85278`).
- M6 (D5) `touch_seen_at` never marks first use: killed (`tests/cli.rs:85309`).
- M7 (D6) `channel DIR` accepts a file: killed (`tests/cli.rs:85375`).
- M8 (D7) existing `machine-id` not checked: killed by the unit test (`channel.rs:1349`) and `tests/cli.rs:85447`.
- M9 (D3) cruise takes the end lock before the channel read lock: killed by `loop_navigator_channel_output_does_not_block_and_warns_once` (`tests/cli.rs:85150`).
- No mutants for D9 and D10 (text, checked by snapshot and unit test), D1 (a test fix), D8 (build check).

## Not verified

- macOS and Windows runs: only Linux tests and the Windows clippy check ran here.
- A real deadlock between two cruise readers under load: not seen in 15 runs of the D1 test and the D3 test; the lock order is from code reading and M9.
