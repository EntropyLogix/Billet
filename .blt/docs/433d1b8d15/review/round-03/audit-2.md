# Audit: B286, round 03 (2)

## Verdict

changes needed

## Code state

`blt-loop audit B286 --extra 2` reported:

- `Code: WARNING: CHANGED since the handoff.`
- `handoff`: `HEAD 21d59873a4d25748a48bea850df2528960290f3a diff 0e16ec17d0de untracked bf90d78929c1 (untracked `src/loop/navigate/talk.rs` is a new work file of this change)`
- `now`: `HEAD 21d59873a4d25748a48bea850df2528960290f3a diff 0e16ec17d0de untracked bf90d78929c1`

The three fingerprint hashes match `/config/workspace/Billet-b286`; the warning comes from the extra note appended to `Fingerprint:` in `.blt/docs/433d1b8d15/review/round-03/handoff.md:40`. Audited the worktree as it is.

## Findings

### 2-1 (P1) Person messages that mention XML tag names lose words in `person_text` and `slash`

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:299-332`
- Problem: Case group: unanchored substring tag matching on person text in `person_text` and `slash`.
  1. Unclosed `<system-reminder>` mention (`talk.rs:301-305`): when a message of the person contains the literal text `<system-reminder>` with no closing `</system-reminder>`, `.map_or(text.len(), ...)` deletes from `<system-reminder>` to the end of the message. When a closed `<system-reminder>...</system-reminder>` block is removed, `text = text.trim().to_string()` (`talk.rs:306`) also strips leading and trailing whitespace from the person's remaining text.
  2. `<command-name>...</command-name>` inside prose or a paste (`talk.rs:314, 322-332`): `slash` searches anywhere in `text` with `between`, so any message or paste that mentions `<command-name>/help</command-name>` is replaced whole by `/help` (or `/` when the tag is empty), losing every other word of the person.
- Reproduce: Write a Claude transcript with two `user` messages: `"Make sure <system-reminder> blocks go away and KEEP THIS IMPORTANT END"` and `"Why does Claude wrap <command-name>/help</command-name> in XML? KEEP MY QUESTION"`, plus an `assistant` reply. Run `CLAUDECODE=1 CLAUDE_CODE_SESSION_ID=sc blt-loop navigate save` in an isolated `HOME` and read `talks/*-claude-sc.md`. The first entry contains only `"Make sure"`, and the second entry contains only `"/help"`.
- Expected: Contract item 1 keeps every text and paste of the person byte for byte. Removing an injected `<system-reminder>...</system-reminder>` block does not cut unclosed literal mentions or trim the person's own whitespace, and `/name ARGS` formatting runs only when the message is a slash-command wrapper, not when `<command-name>` appears inside prose or pasted text.

### 2-2 (P1) Multi-block Codex user messages drop person words or keep loaded skill text

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:287-297, 498-505`
- Problem: Case group: `codex` joins all blocks of `payload["content"]` with `joined_text` before `person_text` filters non-person blocks (unlike `claude` at `talk.rs:435-440` and `parse_codex_message` at `src/loop/navigate/save.rs:1329-1350`, which check each block).
  1. Injected block before person block: when block 0 is `<environment_context>...</environment_context>` (or `# AGENTS.md...`, `<turn_aborted>`, `<skill>`) and block 1 is the person's text, the joined string starts with the `NOT_PERSON` prefix and `person_text` drops the whole message, including the person's words.
  2. Person block before injected block: when block 0 is the person's text (for example `"$blt-loop navigate"`) and block 1 is `<skill>...</skill>`, the joined string does not start with `<skill>`, so `person_text` keeps the full loaded skill body in the talk file.
- Reproduce: Write a Codex transcript with `session_meta`, one `response_item` `user` message whose `content` has `[{"type":"input_text","text":"$blt-loop navigate"},{"type":"input_text","text":"<skill>\n<name>blt-loop</name>\nLOADED_SKILL_SECRET_BODY\n</skill>"}]`, a second `user` message whose `content` has `[{"type":"input_text","text":"<environment_context>\nCWD=/tmp\n</environment_context>"},{"type":"input_text","text":"USER_WORDS_AFTER_ENV"}]`, and an `assistant` reply. Run `CODEX_THREAD_ID=sx blt-loop navigate save` and read `talks/*-codex-sx.md`: `LOADED_SKILL_SECRET_BODY` is written into the talk, and `USER_WORDS_AFTER_ENV` is missing.
- Expected: Contract item 1 keeps every text block of the person byte for byte and drops loaded skill text, `<environment_context>` and other non-person blocks per content block.

### 2-3 (P1) Unreadable or non-UTF-8 `sessions` register is overwritten with only the current session

- Kind: forced failure
- Where: `src/loop/navigate/talk.rs:168-201`
- Problem: Case group: `registered` converts every read failure on `dir.join("sessions")` into an empty string with `fs::read_to_string(...).unwrap_or_default()` (`talk.rs:170`), and `register` (`talk.rs:188-201`) writes a temporary file and renames it over `sessions`.
  1. Unreadable `sessions` file (`PermissionDenied` or other I/O error other than `NotFound`): when `sessions` cannot be opened in a writable `navigator/` directory, `register` succeeds and replaces `sessions` with only the current session, losing all previously registered sessions.
  2. Non-UTF-8 path bytes in `sessions`: `fs::read_to_string` fails with `InvalidData` if any line in `sessions` has a non-UTF-8 path byte, wiping all existing entries on the next `navigate`, `navigate load` or `navigate save` (and `row.path.display()` at line 197 replaces non-UTF-8 bytes with `U+FFFD`).
- Reproduce: Save sessions `s1` and `s2` so `sessions` holds both entries. Run `chmod 000 sessions` as a non-root user (or write `b"claude:s1\t/tmp/ok.jsonl\nclaude:s2\t/tmp/bad\xffpath.jsonl\n"` to `sessions`), then run `CLAUDECODE=1 CLAUDE_CODE_SESSION_ID=s3 blt-loop navigate`. The command exits `0`, and `sessions` holds only `claude:s3`; `claude:s1` and `claude:s2` are gone.
- Expected: Only `io::ErrorKind::NotFound` means an empty register. Any other read error on `sessions` fails the command without overwriting `sessions`, and OS paths in `sessions` preserve earlier entries.

### 2-4 (P2) `--talk` parser mishandles invalid values, duplicate `--talk` and `load --list`

- Kind: normal use
- Where: `src/loop/navigate.rs:3080-3106, 3344-3349`
- Problem: Case group: pre-parsing `--talk` with `words.next_if(|next| next.as_slice() == b"all" || next.ends_with(b"d"))` and not checking `nav.talk` in `load --list`.
  1. Invalid `--talk` values not ending in `d` (`2`, `1D`, `last`, `foo`): `blt-loop navigate --talk last` and `blt-loop navigate --talk 2` push the value as a subcommand and fail with `--talk works only with navigate and navigate load.` instead of `unknown --talk value ...`; `blt-loop navigate load --talk 2` treats `--talk` as having no value (`1d` or `load_talk`) and loads saved state `2`; `blt-loop navigate load 1 --talk foo` prints generic usage instead of `unknown --talk value foo`.
  2. `load --list` with `--talk`: `blt-loop navigate load --list --talk` and `blt-loop navigate load --list --talk all` exit `0` and silently ignore `--talk`, though `src/loop/help.rs:409` allows `--talk` only on `navigate` and `navigate load [N]`.
  3. Duplicate `--talk`: `blt-loop navigate --talk 1d --talk 2d` pushes the second `--talk` as a subcommand and prints `--talk works only with navigate and navigate load.`.
- Reproduce: Save two states in an isolated project, then run `blt-loop navigate load --talk 2` (exits `0` and loads state `2` with `1d` talk), `blt-loop navigate --talk last` (prints `--talk works only with navigate and navigate load.`), `blt-loop navigate load --list --talk all` (exits `0` and lists states only), and `blt-loop navigate --talk 1d --talk 2d`.
- Expected: Invalid `--talk` values on `navigate` and `navigate load` report `unknown --talk value ...`, `--talk` is refused with `load --list` and when given twice, and a bad value right after `--talk` is not silently read as a saved state number or subcommand.

### 2-5 (P2) Surviving mutant: no test verifies that `started` comes first when `sessions` is non-empty

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:183`; `src/loop/navigate/talk.rs:1601-1641`; `tests/cli.rs:59392-59445`
- Problem: Architecture decision 4 requires `started` to be read as the first entry of the register, and Contract item 1 keeps copied record IDs in the session first in the register. Mutating `out.insert(0, session);` at `src/loop/navigate/talk.rs:183` to `out.push(session);` is not caught by any unit or CLI test, because existing tests check an unrecorded `started` ID only when `sessions` is missing or empty.
- Reproduce: In a temporary copy of the repository, replace `out.insert(0, session);` at `src/loop/navigate/talk.rs:183` with `out.push(session);` and run `cargo test --locked --bin blt-loop` and `cargo test --locked --test cli loop_navigator_talk`. All tests pass (exit `0`).
- Expected: A test writes a non-empty `sessions` file and a `started` file with a different session ID not yet in `sessions`, and asserts that `registered` places the `started` session at index `0` before the entries from `sessions` (so the `out.push(session)` mutant fails).

### 2-6 (P3) `loop/README.md` removal instructions omit that a running session writes its talk again

- Kind: normal use
- Where: `loop/README.md:1106-1110`
- Problem: Contract item 8 requires `loop/README.md` to explain how to remove private talk files, and the navigator's round-03 note on B286 (`2026-12-23 13:27:24 UTC`) specifies naming `talks/`, `sessions` and `started` and saying that the talk of the running session comes back with the next `save` or `--talk`. Lines 1107-1108 name the three paths, but do not say that a running navigator session recreates its talk from its live transcript on the next `save` or `--talk`.
- Reproduce: Read `loop/README.md:1106-1110`; in a probe with a running session `s1`, remove `talks/`, `sessions` and `started`, then run `navigate save` in `s1`: `talks/*-claude-s1.md` is written again from `s1`'s transcript.
- Expected: `loop/README.md` adds in Basic English that the talk of the running session comes back with the next `save` or `--talk` while its transcript is still there.

## Verified claims

- Round-02 decision and round-03 handoff:
  - D1: `grep -rn "before this session" src tests loop` exited `1` with no output; `src/loop/navigate/talk.rs:765` and unit test `section_frame_says_how_to_read_the_past` (`src/loop/navigate/talk.rs:1808-1815`) check `This is the past talk with the person.` and passed.
  - D2: `mark_start` (`src/loop/navigate/save.rs:2085-2093`) returns early when `role_session()` (`BLT_LOOP_SUPERVISED=1`) is true, covering both `start()` (`src/loop/navigate.rs:2271`) and `show_start_once()` (`src/loop/navigate/save.rs:2432`). CLI test `loop_navigator_role_session_is_not_started_or_registered` (`tests/cli.rs:59192-59227`) passed, and mutant M2c below failed when the guard was dropped.
  - D3: `loop/README.md:1107-1108` names `talks/`, `sessions` and `started` (with the running-session omission reported in 2-6).
  - Gates and no-hook rule: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo clippy --locked --target x86_64-pc-windows-msvc -- -D warnings`, `cargo test --locked -q` (146 unit tests in `blt-loop`, 1047 passed and 1 ignored in `cli`, 23 + 14 tests in `blt`), and `cargo +1.89 test --locked -q` all exited `0`. `git diff 21d59873a4d25748a48bea850df2528960290f3a -- src/commands.rs` is empty (Contract item 7), and `/config/workspace/Billet-b286` `git status` is unchanged.
- Real transcript schema check (structure, record types, keys, flags and ID counts only; no message text printed):
  - Checked local transcripts under `~/.claude/projects`, `~/.codex/sessions`, `~/.codex/archived_sessions` and `~/.gemini/antigravity-cli/brain`: confirmed Claude `queued_command` modes, `AskUserQuestion` `toolUseResult` shapes (`answers` + `questions`, and string result when `is_error` is true) and shared `uuid`s across forked files; Codex `response_item` shapes, `compacted` records, preserved `payload.id`s across `forked_from_id` sessions and multi-block `user` messages (which led to 2-2); Antigravity `USER_INPUT` with `<USER_REQUEST>`, `PLANNER_RESPONSE`, `GENERIC`, `SYSTEM_MESSAGE` and `transcript_full.jsonl`.
- Full-round probe cases (all probes ran in `/tmp/tmp.qZN83TSirG` with isolated `HOME`, `XDG_CONFIG_HOME` and `XDG_STATE_HOME`, deleted at the end):
  - files: missing, unreadable, not made by the tool, empty — checked by a probe (missing and `0000` transcripts with and without talk files; empty `0`-byte, foreign `żółw-foreign.md`, and `## żółw` files in `talks/`; `0000` and non-UTF-8 `sessions` file, which found 2-3).
  - a tool or command failing in the middle of a change: all or nothing — checked by a probe (`talks` blocked by a regular file and `talks/2026-12-20-claude-s1.md` blocked by a directory during `navigate save`: exited `2` with a `Next:` line, wrote no `1.txt`, and removed temporary `.tmp.` files).
  - parallel work: other loops, other issues changing main — checked by a probe (16 concurrent `navigate save` and `navigate load --talk all` processes across 4 sessions exited `0` with intact talk files and no leftover `.tmp.` files; supervised role sessions with `BLT_LOOP_SUPERVISED=1` left `started`, `sessions` and `talks/` untouched).
  - the repository: submodules, nested checkouts, renames, long histories — checked by a probe (a linked git worktree shared the main checkout's navigator state directory and talk list; a moved transcript fell back to `find_transcript`; a 15,000-record transcript across 11 days with a 100 KB paste and 300 tool calls in a row kept the paste byte for byte and collapsed the 300 tool calls into one work line).
  - the system: another OS, another git version, long paths, a file system that ignores letter case — checked by a probe (`x86_64-pc-windows-msvc` clippy gate, `TZ=America/New_York` across a summer time jump vs `TZ=Europe/Warsaw`, and path-traversal session ID `../../evil` sanitized by `safe_name` so no file left `talks/`).
  - a run started again or stopped in the middle — checked by a probe (a leftover `.2026-12-20-claude-s1.md.tmp.99999` file and an unterminated trailing JSONL line in a growing transcript were skipped without error on `navigate --talk all`, and once the JSONL line completed the next `navigate --talk all` wrote the completed entry).
- Behavioral mutants (made in an isolated copy in `/tmp/tmp.qZN83TSirG/copy`, deleted at the end):
  - Contract 1 byte-for-byte text (`M1a`, trimming text in `Reader::add` at `talk.rs:64`): killed by `claude_words_stay_byte_for_byte`.
  - Contract 1 message during work (`M1b`, disabling `queued_command` in `claude` at `talk.rs:423`): killed by `claude_queued_message_is_kept_once`.
  - Contract 1 question dialog answers (`M1c`, returning empty string in `answers_in_order` at `talk.rs:400`): killed by `claude_dialog_keeps_question_options_then_answers` and `codex_dialog_keeps_question_options_then_answers`.
  - Contract 1 slash command arguments (`M1d`, dropping `<command-args>` in `slash` at `talk.rs:326`): killed by `claude_slash_command_keeps_its_arguments`.
  - Contract 1 compaction summary exclusion (`M1e`, dropping `isCompactSummary` guard at `talk.rs:431`): killed by `claude_compaction_drops_the_summary_and_keeps_the_text_before`.
  - Contract 1 one work line per tool run (`M1f`, disabling `in_work` merge in `days` at `talk.rs:688`): killed by `claude_tool_run_is_one_work_line`, `codex_tool_run_is_one_work_line` and `antigravity_keeps_words_and_one_work_line`.
  - Contract 1 side-chain exclusion (`M1g`, disabling `isSidechain` skip in `read` at `talk.rs:259`): killed by `claude_drops_results_system_texts_and_side_chains`.
  - Contract 1 cross-session ID deduplication (`M1h1`, fresh `HashSet` per session in `refresh` at `talk.rs:230`): killed by `refresh_keeps_a_copied_record_in_the_first_session_only`.
  - Contract 1 order by time then file line (`M1h2`, reversing `entry.line` tie-break in `days` at `talk.rs:676`): killed by `equal_times_keep_the_order_of_the_file`.
  - Contract 1 local time zone and DST (`M1i`, forcing `utc(epoch)` in `local` at `talk.rs:607`): killed by `loop_navigator_talk_days_follow_the_local_time_zone`.
  - Contract 2 path update in register (`M2a`, skipping path replacement in `register` at `talk.rs:191`): killed by `register_seeds_started_and_replaces_paths_in_place`.
  - Contract 2 `started` placed first in register (`M2b`, `out.push(session)` instead of `out.insert(0, session)` at `talk.rs:183`): **survived** both `--bin blt-loop` and `--test cli loop_navigator_talk` (reported as Finding 2-5).
  - Contract 2 loop role sessions excluded (`M2c`, `role_session` returning `false` at `save.rs:2065`): killed by `loop_navigator_role_session_is_not_started_or_registered`.
  - Contract 3 private file mode `0600` (`M3a`, `0o644` in `write_private` at `talk.rs:150`): killed by `loop_navigator_save_writes_private_talk_files_and_registers`.
  - Contract 3 & 4 refresh on talk load (`M3b`, skipping `talk::refresh` in `talk_before` at `save.rs:2412`): killed by `loop_navigator_talk_without_saved_state_comes_before_next`.
  - Contract 4 same-day file order by first entry then session ID (`M4a`, dropping `first` from sort key in `day_files` at `talk.rs:748`): killed by `section_selects_days_in_order_and_names_older_days`.
  - Contract 4 `--talk` with no value uses `load_talk` (`M4b`, hardcoding `Days(1)` in `talk_option` at `navigate.rs:2740`): killed by `loop_navigator_talk_options_and_setting`.
  - Contract 4 current session counted only after earlier registration (`M4c`, registering before reading in `talk_before` at `save.rs:2409`): killed by `loop_navigator_talk_counts_the_current_session_only_when_registered_before`.
  - Contract 5 output order before `Next:` (`M5a`, emitting `Next:` before `talk` in `load_state` at `save.rs:2474`): killed by `loop_navigator_talk_without_saved_state_comes_before_next`.
  - Contract 5 `Missing:` suppressed when talk file exists (`M5b`, dropping `if !has_file` in `section` at `talk.rs:805`): killed by `refresh_goes_on_after_missing_unreadable_and_no_reader`.
  - Contract 6 loaded talk not saved twice (`M6`, keeping `tool_result` string content in `claude` at `talk.rs:451`): killed by `a_talk_file_read_in_a_session_is_not_in_its_talk`.
  - Points without mutants: Contract item 4 `load_talk` loop-file schema check (`src/loop/config.rs:770-784`, configuration), Contract item 5 static frame wording (`src/loop/navigate/talk.rs:764-766`, text), Contract item 7 `blt start` / `src/commands.rs` unchanged (no product code changed), and Contract item 8 help, `loop/roles/navigator.md`, `loop/README.md` and snapshots (text and documents).
- What can be smaller (per the navigator's round-03 note on B286): `src/loop/navigate/save.rs` and `src/loop/navigate/talk.rs` duplicate XML tag slicing (`extract_tag` and `between`), slash-command parsing (`slash_command` and `slash`), JSON string-or-object argument decoding (`arg_json` and `parsed`), block text joining (`value_text` and `joined_text`) and `apply_patch` file-header scanning (`parse_patch_paths` and `work_line`); sharing one small helper set between `save.rs` and `talk.rs` would cut roughly 80-100 lines and keep tag/block rules in one place.

## Not verified

- Running the test suite on macOS and Windows hosts (checked Windows compilation on Linux with `cargo clippy --locked --target x86_64-pc-windows-msvc -- -D warnings`; running `cargo test` on macOS and Windows would confirm `_localtime64_s` at runtime and case-insensitive APFS/NTFS behavior when two session IDs differ only in letter case).
- The post-merge interactive trial on this project's real talk (`Done when` last item), which the navigator and person run after merge.
