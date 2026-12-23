# Audit: B286, round 02 (gate)

## Verdict

changes needed

## Code state

The header `Code:` line matches the handoff (`HEAD 21d59873a4d25748a48bea850df2528960290f3a diff 179cfd258a56 untracked e11edb18a098`). `git status --short` in `/config/workspace/Billet-b286` shows the 11 modified files and the untracked `src/loop/navigate/talk.rs` and `.blt/docs/433d1b8d15/` named by the handoff; no other code file changed. Probes, logs and the mutant copy ran in `/config/workspace/Billet/tmp/gate-b286-r02` and were removed at the end.

## Findings

### gate-1 (P2) Talk frame says "before this session", false after a compaction

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:770` (`section` frame); `src/loop/navigate/talk.rs:1813` (`section_frame_says_how_to_read_the_past` pins the same text)
- Problem: Contract item 5 asks for the frame to say that this is the past. The navigator note on B286 at 2026-12-23 13:15:45 says the frame says "before this session", which is not true after a compaction, when the talk is of this session too, and asks for `This is the past talk with the person.` The code prints `This is the talk with the person before this session. It is the past: ...`. A probe with `navigate load --talk` printed this line. After the same session was registered, its own talk file was listed below that line, so the talk was of this session too.
- Reproduce: Make one registered talk file and run `blt-loop navigate load --talk` (or `blt-loop navigate --talk`). Read the first line after `--- talk ---`. It says `This is the talk with the person before this session.` After a compaction, run `--talk all` twice with the same session ID: the second run lists the current session's own talk file under that line.
- Expected: The frame starts `This is the past talk with the person.`; the rest of the frame stays; the frame test that pins the old text is updated.

### gate-2 (P2) Role sessions enter the register through `started`

- Kind: normal use
- Where: `src/loop/navigate.rs:2271` (`start` calls `save::mark_start` with `current_session_id()`); `src/loop/navigate/save.rs:2429` (`show_start_once` calls `mark_start` with `current_session_id()`); `src/loop/navigate/save.rs:2085-2090` (`mark_start` writes `started` with no role check); `src/loop/navigate/talk.rs:179-183` (`registered` inserts the `started` ID as a registered session)
- Problem: Contract item 2 says sessions of loop roles are never registered. `talk_before` and `save_state` skip a role session (`current_session()` checks `BLT_LOOP_SUPERVISED=1`), but `start()` and `show_start_once()` still call `mark_start` with `current_session_id()`. So a role session that runs `navigate` or `navigate load --talk` writes its `AGENT:ID` to `started`. The next talk command reads `started` as a registered session, writes `talks/<day>-<agent>-<id>.md` for the role session and can list it in the talk section. This is the same case group as the previous decision D6.
- Reproduce: Scratch project with a Claude transcript and env `CLAUDECODE=1 CLAUDE_CODE_SESSION_ID=role1 BLT_LOOP_SUPERVISED=1`. Run `blt-loop navigate load --talk` (exit 0). `started` becomes `claude:role1`. Then run `blt-loop navigate --talk all` with `CLAUDE_CONFIG_DIR` set to the transcript dir: `talks/2026-12-16-claude-role1.md` is created with the role session's words, and `/talks/2026-12-16-claude-role1.md` is listed in the talk section (exit 0). Plain `blt-loop navigate` in a role session also writes the role ID to `started`.
- Expected: A role session (`BLT_LOOP_SUPERVISED=1`) is never written to `started` or to the register, never gets a talk file and is never listed, through `navigate`, `navigate load --talk`, `navigate --talk` and `save`. Add a test for the role `navigate`/`load --talk` path followed by another talk command. The existing test `tests/cli.rs:59110` checks `sessions` and the talk file only right after `save` and `load --talk`, so it does not catch the `started` path.

### gate-3 (P3) README removal steps leave `started`, so old talks come back

- Kind: normal use
- Where: `loop/README.md:1106-1108`
- Problem: Contract item 8 requires the README to say how to remove the talks. The README says to remove the `talks/` directory and the `sessions` file. It does not name `started`. A later talk command reads the old session ID in `started` as a registered session, finds its transcript and writes the old talk files again. A probe removed `talks/` and `sessions` after `navigate` and `save`, left `started`, then ran `blt-loop navigate load --talk all` with the transcript dir: `talks/2026-12-16-claude-s1.md` was written again.
- Reproduce: In a project, run `blt-loop navigate` and `blt-loop navigate save` in a session with a transcript, so `started`, `sessions` and `talks/` exist. Remove `talks/` and `sessions` as the README says. Then run `blt-loop navigate load --talk all` with the transcript present: `talks/2026-12-16-claude-s1.md` is back.
- Expected: The README removal steps include the `started` file too (or the navigator state directory), so an old `started` ID does not recreate an old session's talk files on a new session's talk load while the transcript is still there. Keep the text short Basic English.

## Verified claims

### Gates and handoff checks

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test -q`: exit 0; lib 14 passed, `blt-loop` 146 passed, `cli` 1046 passed and 1 ignored, `loop_prompts` 23 passed. The counts match the handoff.
- Both channel tests named in the handoff (`loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` and `loop_navigator_channel_listen_lock_two_waits_and_always_next`) passed 5 of 5 pairs; no channel code changed.
- `git diff main --stat` has no change to `src/commands.rs`, `src/lib.rs`, `blt start` or a hook. `render` in `src/loop/navigate/save.rs` is unchanged; the saved-state tests pass (stamps and `N.txt` format unchanged).
- `loop/README.md`, role text, help and snapshots pass the full suite; changed agent-read texts are short Basic English; no comments in added Rust.
- `cleanupPeriodDays` default 30: confirmed in the local Claude Code 2.1.357 binary text (`They end after cleanupPeriodDays (30 days by default).`).

### Previous decision D1-D17

- D1 compaction summaries dropped: Claude probe with `isCompactSummary` string and array records kept text before and after and dropped both summaries; test passes; mutant M2 killed.
- D2 queued attachments read, queue log ignored: Claude probe kept `queued_command` once and dropped `queue-operation` content; test passes; mutant M3 killed.
- D3 Codex one person copy, dialog answers: Codex probe kept one text from `response_item` (ignored `event_msg`), kept question/options before answers and dropped the rest; test passes; mutant M7 killed.
- D4 one work line with description or tool and file name: Claude, Codex and Agy probes showed one line per run with the description / file names and no long command; tests pass; mutant M4 killed.
- D5 equal-time order: Claude probe question/options came before the answer at the same timestamp; test passes.
- D6 register rules: `started` seeding, new-session timing and path replacement work by probe/unit test; the role-session path still fails through `started` -> gate-2.
- D7 missing and no-reader lines: probe showed `Missing: opencode:o1: no transcript reader for opencode`, `Missing: claude:missing: no transcript and no talk file` and no line for a session with a talk file; unit/CLI tests pass; mutant M8 killed.
- D8 copied record IDs and refresh: probe kept one shared UUID in the first registered session's talk and none in the second; `navigate --talk` refreshed a changed second transcript; unit test passes; mutant M5 killed.
- D9 `load_talk` only for `navigate load`: probe showed plain `navigate` with setting printed no talk, `navigate load` printed it, `load --talk 1d` overrode it; CLI test passes.
- D10 same-day order and registered-only selection: probe with first entries 08:00, 10:00 (two sessions) listed by first entry then session ID (m, a, z); unregistered file and `notes.md` were absent; unit/CLI tests pass.
- D11 frame and order: probe showed start view, `No saved navigator states.`, talk section, then `Next:`; talk words absent; frame has the read-all/fallback sentences; mutant M12 killed; the frame's false first sentence is gate-1.
- D12 compaction point names one command: read `loop/roles/navigator.md:64-75`; compaction point names `{{LOOP}} navigate --talk` and keeps the summary sentence; new session uses `{{LOOP}} navigate load --talk`; role/snapshot tests pass.
- D13 help: `navigate --help` and `navigate load --help` show `--talk [Nd|all]`, `load_talk` and the default; full suite passes.
- D14 tests and mutants: all Done-when cases have made-transcript or CLI tests; 12 own mutants M1-M12 were all killed (see Mutants); the role test gap is in gate-2.
- D15 full suite and handoff counts: pass; counts match.
- D16 channel test: the handoff names the two channel tests and says the round-01 test name and log are gone; both named tests pass 5 of 5 pairs, the full suite passes and the channel code is untouched. The original one-off test cannot be named from the lost round-01 log.
- D17 missing/unreadable per session: probe with a `chmod 000` transcript first and a good transcript second wrote the good talk file, printed `Missing: claude:bad: transcript not readable (...) and no talk file`, and exited 0; unit/CLI tests pass.

### Probes (made transcripts; no real transcript message text printed)

- Claude (28/28 checks): person and navigator texts byte for byte (Unicode, spaces, 6 KB paste), queued attachment once, queue log ignored, compaction summaries absent, dialog question/options before answers, slash arguments `/blt-loop dev B286 --rounds 2` and `/clear`, duplicate UUID once, new-ID edit both kept, partial reply kept, no-ID twice, no-time kept, one work line with description/tool+file names, long command and exclusions absent.
- Codex (11/11 checks): one copy per person message, injected texts/thinking/developer absent, request dialog answers with questions/options and rest dropped, work line `exec_command; apply_patch a.rs b.md`, long command and outputs absent, order and day header right.
- Agy (7/7 checks): `<USER_REQUEST>` text kept, metadata/thinking/tool output/system absent, `transcript_full.jsonl` preferred over truncated `transcript.jsonl`, work line `List agy files; view_file lib.rs`, long command absent.
- Local time: TZ=America/New_York over the 2026-03-08 change wrote 2026-03-07 23:30 and 2026-03-08 01:30/03:30; TZ=Europe/Warsaw wrote 2026-03-08 05:30/07:30/08:30.
- CLI: save registered sessions with `sessions` 0600, `talks/` 0700, talk files 0600; prune removed old `N.txt` and left talk files; selection `--talk`, `1d`, `2d`, `all`, `load N --talk`, settings `2d`/`all`, plain `navigate` unaffected, wrong `load_talk` values reported, `0d` and `--talk show x` refused exit 2; saved-state output order; no state output order; no talk text printed; missing/unreadable lines; new-session timing with `started`; shared UUID across sessions; refresh on `navigate --talk`; a read talk file not in the next session's talk.
- Real transcript structure only (types, keys, counts, times, hashes; no text): Claude `ea75a321-….jsonl`, one Codex rollout file, and 475 Agy `transcript_full.jsonl` files match the forms the readers use (Agy `USER_INPUT` always has one `<USER_REQUEST>` pair; Codex `response_item`/`event_msg` forms; Claude queued/compaction/attachment forms).

### Mutants

Ran in the isolated copy `/config/workspace/Billet/tmp/gate-b286-r02/mutant`, one product change at a time, each named test alone; all 12 killed:

- M1 slash args dropped -> `claude_slash_command_keeps_its_arguments` failed.
- M2 compaction summary kept -> `claude_compaction_drops_the_summary_and_keeps_the_text_before` failed.
- M3 queued attachment ignored -> `claude_queued_message_is_kept_once` failed.
- M4 description dropped from work line -> `claude_tool_run_is_one_work_line` failed.
- M5 seen set fresh per session -> `refresh_keeps_a_copied_record_in_the_first_session_only` failed.
- M6 tool result kept as person text -> `claude_drops_results_system_texts_and_side_chains` failed.
- M7 Codex answers dropped -> `codex_dialog_keeps_question_options_then_answers` failed.
- M8 no-reader missing line dropped -> `refresh_goes_on_after_missing_unreadable_and_no_reader` failed.
- M9 role session registered -> `loop_navigator_save_writes_private_talk_files_and_registers` failed.
- M10 default `--talk` changed 1d to 7d -> `loop_navigator_talk_options_and_setting` failed.
- M11 talk file mode 0600 to 0644 -> `loop_navigator_save_writes_private_talk_files_and_registers` failed.
- M12 talk after `Next:` with no saved state -> `loop_navigator_talk_without_saved_state_comes_before_next` failed.

Points without mutants: help, README, role text and snapshots (documents/text need none); `load_talk` config validation (configuration; test exists); local time, selection/order, started seeding, missing lines, frame wording and the role-session path were checked by probes and code reading (the failures are findings gate-1, gate-2, gate-3).

## Not verified

- Native Windows and macOS local-time runs: code read and the Windows-target clippy command passes, but no run on those OSes. Confirm with a run there.
- A file system that ignores letter case and very long state paths: talk file names use `safe_name(sid)`; no run on such a file system or with long paths. Confirm on such a system.
- Concurrent register/talk writes: the code writes temp files and renames them; I did not run parallel write probes this round. Confirm with forced concurrent saves/loads.
- Real talk words: only structure was read here (no message text printed); the navigator's round-02 trial on the real session reported all words, nothing twice, and one frame point (gate-1).
- `--talk` values without a final `d` (for example `load --talk abc`, plain `navigate --talk abc`) are not parsed as a talk value; they still exit 2 with a saved-state or `--talk works only...` message. Desired wording would need a contract decision; not reported as a finding.
