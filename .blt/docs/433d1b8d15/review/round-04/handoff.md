# Handoff: B286, round 04

## Summary

L1 to L6 done. Text that the agent program put in a message goes only by its form (a whole record or a whole block); person text with tags stays byte for byte. Codex blocks are filtered one by one. The register is not replaced when it cannot be read. `--talk` parsing is strict. New test for `started` first. README says when the talk comes back.

## Changes

Before the code change I mapped the real record forms with scripts that print only counts and shapes, no message text (all Claude Code, Codex and Antigravity transcripts on this machine):

- Claude Code: `<system-reminder>` is only in `isMeta` records (62 whole, 8 in blocks) and in compaction summaries (36, `isCompactSummary`); 0 in person records. Skill text (`Base directory for this skill`) is only in `isMeta` records (1145 of 1145). `Caveat:` 0 times. `This session is being continued` only with `isCompactSummary` (36 of 36). In person records the agent forms are whole records: `<task-notification>` 1643 of 1643 end with its close tag, `<local-command-stdout>` 101 of 101, `<bash-stdout>…</bash-stderr>` 22 of 22, `[Request interrupted by user]` / `[Request interrupted by user for tool use]` exact texts 13 of 13. Slash wrappers: 1128 `message,name,args`, 376 `name,message,args`, 9 `message,name`; all of the whole record, args last.
- Codex: every agent block is its own `input_text` block and whole: `environment_context` 3203, `turn_aborted` 2632, `skill` 447, `codex_internal_context` 252, `user_shell_command` 12, all start with the open tag and end with the close tag; `# AGENTS.md instructions` 733 of 733 end with `</INSTRUCTIONS>`. Person text and agent blocks are in separate blocks of one message (706 `[AGENTS, environment_context]`).
- Antigravity: `USER_INPUT` is `<USER_REQUEST>\n…\n</USER_REQUEST>\n<ADDITIONAL_METADATA>…` (6338 + 1770); 6 cut records have no end.

Code (`src/loop/navigate/talk.rs`):

- L1: `NOT_PERSON` (a prefix search) and `person_text` (removed reminders anywhere, `trim`) are gone. New `only_blocks(text, names)`: true only when the whole text is one or more complete blocks of the agent's tag names, with only white space between. `claude_text` drops such a text (names `CLAUDE_BLOCKS`) or an exact interrupt text (`CLAUDE_TEXTS`), else gives `slash(text)` or the text unchanged. `slash` reads only a record that is wholly the wrapper: `command-message` / `command-name` blocks, then `command-args` to the end of the record (args byte for byte, also with tags in them); any other text returns `None` and the record is kept as it is. `Caveat:`, `This session is being continued…` and `Base directory for this skill` are no longer text rules: real records of those are `isMeta` or `isCompactSummary`, which `claude()` already skips.
- L1, all agents: Antigravity `agy_request` takes the request only when the content starts with `<USER_REQUEST>`, ends it at the first `</USER_REQUEST>` that is followed by `<ADDITIONAL_METADATA>` or by the end, and takes away only the one `\n` on each side. Other content is kept whole.
- L2: `person_blocks(value, filter)` filters each content block, drops empty ones, then joins with `\n`. Used for Codex user messages (`codex_text`: `CODEX_BLOCKS` whole blocks and the whole `# AGENTS.md instructions … </INSTRUCTIONS>` block), Codex assistant messages (no filter), and Claude queued prompts in list form (`claude_text`). `joined_text` is gone.
- L3: `registered` returns `io::Result`. Only `NotFound` gives an empty register; other errors come back with the file path. The file is read as bytes; paths are kept as bytes on Unix (`path_of`, `path_bytes`), so non-UTF-8 paths stay. `register` uses `registered(dir)?` and writes bytes. `write_private` takes `&[u8]`. Callers in `src/loop/navigate/save.rs` (`save_state`, `talk_before`) give the error to `talk_error`; its text is now `cannot read or write the navigator talk in DIR: ERROR.` with `Next: make that directory and its files readable and writable, then run the command again`.
- L4 (`src/loop/navigate.rs`, `navigate`): after `--talk` the next word is its value unless it starts with `--`; a wrong value gives `unknown --talk value …`. A second `--talk` gives `--talk is given two times.` `--talk` with `--list` gives `--talk does not work with navigate load --list.`
- L5: tests below; no code change.
- L6: `loop/README.md` removal paragraph: while the transcript of the running session is there, its talk comes back: the next `save` writes it, and `--talk` writes it after a `navigate` command has put the session in the register again. See Disputed for why it is not only "next `save` or `--talk`".

Tests changed to the real forms: `claude_slash_command_keeps_its_arguments` (a non-meta person text that starts with `Base directory for this skill` is now kept), `claude_drops_results_system_texts_and_side_chains` (the reminder is its own block), `codex_keeps_one_copy_of_each_message` (AGENTS block has its real `</INSTRUCTIONS>` end), CLI `loop_navigator_talk_options_and_setting` (`--talk 1d show x` for the "works only" error, as `show` is now read as the value).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| L1 Claude | `claude_person_text_with_tags_stays_byte_for_byte` (`src/loop/navigate/talk.rs`): the two lead-1 messages, reminders at start / middle / with spaces around, `<task-notification>` and slash wrapper followed by words, `Caveat:`, `This session is being continued…`, interrupt text with more words, whole `<skill>` and `<environment_context>` in Claude, a bash tag in a block, a queued list prompt: each asserted as ` person\n{text}\n` byte for byte. Wrapper with tags in args gives `/x use <command-name>y</command-name> and </command-args> here`. Whole bash record, whole reminder blocks with spaces, a reminder block in a queued list: absent. Case group: string record, text block, queued prompt; all in this test. |
| L1 Antigravity | `antigravity_request_ends_at_its_own_close_tag`: `</USER_REQUEST>` in the request and its blank lines kept; a cut record and content with no leading tag kept whole; metadata absent. |
| L2 | `codex_blocks_are_filtered_one_by_one`: person block then `<skill>` (skill body absent), `<environment_context>` then person block (person kept), AGENTS + environment only (no entry), tags in the middle of a block, `<system-reminder>` in Codex, and a person text that starts with `# AGENTS.md instructions`: all kept byte for byte; exactly 6 person entries. |
| L3 | `register_does_not_replace_a_file_it_cannot_read` (mode 000: `registered` is `PermissionDenied` naming `sessions`, `register` fails, file bytes unchanged; missing file gives an empty register), `register_keeps_path_bytes_that_are_not_utf8` (path `/t/caf\xe9.jsonl` read and written back byte for byte). CLI `loop_navigator_talk_keeps_a_register_it_cannot_read` (`tests/cli.rs`): `save`, `load`, `--talk` of a new session all exit 2 with `cannot read or write the navigator talk in`, and `sessions` keeps its bytes. Case group: the three commands that register. |
| L4 | CLI `loop_navigator_talk_option_is_strict`: `load --talk 2`, `--talk last`, `--talk 1D`, `load --talk foo`, `--talk -1d` (unknown value), `--talk 1d --talk 2d`, `load --talk --talk` (two times), `load --list --talk all`, `load --talk --list` (with `--list`): exit 2, no stdout, exact error. `load 2 --talk 1d` still works. |
| L5 | `register_puts_an_unlisted_started_session_first`: `sessions` with two rows and `started` `claude:new` gives `[claude:new, claude:a, codex:b]`, and `register` writes `started` first. |
| L6 | `loop/README.md` paragraph read; CLI `loop_navigator_talk_comes_back_after_removal`: after removing `talks/`, `sessions`, `started`, `save` writes the file again; after a second removal the first `--talk` lists nothing and the second lists the file. |
| Fails without the fix | Each fix put back to the round-03 code in place, test run, file restored (`cmp` OK): L1 `claude_person_text_with_tags_stays_byte_for_byte` FAILED (talk.rs:998); L2 `codex_blocks_are_filtered_one_by_one` FAILED; Antigravity `antigravity_request_ends_at_its_own_close_tag` FAILED; L3 `register_does_not_replace_a_file_it_cannot_read` FAILED (talk.rs:1923) and CLI `loop_navigator_talk_keeps_a_register_it_cannot_read` FAILED (cli.rs:59447); non-UTF-8 `register_keeps_path_bytes_that_are_not_utf8` FAILED; L5 mutant `insert(0, …)` to `push(…)`: `register_puts_an_unlisted_started_session_first` FAILED (talk.rs:1883); L4 old parsing: `loop_navigator_talk_option_is_strict` FAILED (cli.rs:59381). |
| Real forms | The counts in Changes: every agent record or block that the round-03 rules dropped in the real transcripts has the whole form that the new rules drop, so no real record changes side. Not verified: a run of the new code on the real navigator talk (the navigator's trial). |

## Contract notes

- CA1: done in round 01-03; this round keeps only the dialog answers (`answers_in_order` not changed; `claude_dialog_keeps_question_options_then_answers`, `codex_dialog_keeps_question_options_then_answers` pass).
- CA2: done; "when in doubt, keep" is now also the rule for tags (L1, L2). `claude_record_ids_edits_and_partial_replies` and `refresh_keeps_a_copied_record_in_the_first_session_only` pass.
- CA3: done; `save` registers (`loop_navigator_talk_counts_the_current_session_only_when_registered_before` passes); a read error now stops it (L3).
- CA4: done; `section_selects_days_in_order_and_names_older_days` passes, no change.

## Checks run

After the last edit:

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test --locked`: exit 0 (bin 152 passed; cli 1050 passed, 1 ignored as before; others pass).

## Disputed

- L6 wording: the decision asks for "the next `save` or `--talk`". That is true for `save`, but by contract point 4 ("The current session counts only when it was registered before the command ran") the first `--talk` after the removal only registers the session and lists nothing; `loop_navigator_talk_comes_back_after_removal` shows it. The README says what the code and the contract do. No code change.
- Left by form, on purpose: a person message that is wholly a complete block of an agent tag of that agent (for example only `<task-notification>…</task-notification>` in Claude Code, or only `<skill>…</skill>` in one Codex block) is dropped, as it has the same form as the agent's block. Tags of the other agent, and tags with any person words around them, are kept.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b286
Branch: b286-let-the-navigator-s-talk-with-the-person-last-over-a-reset-and-a-compaction
Fingerprint: HEAD 21d59873a4d25748a48bea850df2528960290f3a diff 67fff62ed963 untracked 007c0bab626e
Change: 7efbf76f46ef81c7926fc80739bb278eb5bdff80
Change base: 21d59873a4d25748a48bea850df2528960290f3a
Change tree: b7f176f2f8ada1524ddf34a34eb19c0ad313eb0d
