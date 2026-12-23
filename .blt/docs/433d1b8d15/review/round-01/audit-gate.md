# Audit: B286, round 01 (gate)

## Verdict

changes needed

## Code state

The header `Code:` line matches the handoff (`HEAD 21d59873a4d25748a48bea850df2528960290f3a diff 776394faf4d2 untracked e67bd698a3d0`). `git status --short` in `/config/workspace/Billet-b286` shows the five modified files (`loop/README.md`, `loop/roles/navigator.md`, `src/loop/config.rs`, `src/loop/navigate.rs`, `src/loop/navigate/save.rs`) and the new `src/loop/navigate/talk.rs` plus the untracked B286 documents that the handoff names. No other code file changed. Probes and mutant copies ran in `/config/workspace/Billet/tmp/gate-b286` and were removed after.

## Findings

### gate-1 (P1) Claude compaction summaries are kept as words of the person (T1)

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:302-334` (`parse_claude` `"user"` branch has no `isCompactSummary` check)
- Problem: Contract item 1 says compaction summaries are not in the talk. Real Claude transcripts mark summaries with `type: "user"` and `isCompactSummary: true`. The reader keeps them byte for byte as person text. The snapshotted real transcript has 2 such records; both are in the talk. A made transcript with `isCompactSummary: true` also keeps its summary.
- Reproduce: Make a Claude transcript with a user record with `isCompactSummary: true` and `"content": "REAL COMPACT SUMMARY"`. Run `blt-loop navigate save` with a scratch `CLAUDE_CONFIG_DIR` and state home. The talk file has `## 09:01 person` followed by `REAL COMPACT SUMMARY`.
- Expected: Compaction summary records (and their boundary records) are dropped; text from before a compaction stays. Add a made-transcript test with a compaction in the middle.

### gate-2 (P1) Claude queued messages miss the attachment record and duplicate the queue log (T2)

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:306-319` (`attachment` is read only inside `type: "user"` and only with key `content`), `src/loop/navigate/talk.rs:408-412` (`queue-operation` content is added as person text)
- Problem: Real Claude queued messages are top-level `type: "attachment"` records with `attachment.type = "queued_command"` and `attachment.prompt` (46 in the snapshotted transcript). The reader never matches top-level `attachment`, so these records are not kept as the contract says. Instead it adds the content of `queue-operation` enqueue records (a queue log, not a talk record) as person text. When the same text later appears as a user message, it is in the talk twice (4 normal queued copies were duplicated in the snapshot). The synthetic probe had the attachment, the queue log and the user message: the talk had `queued while working` twice and never read the attachment.
- Reproduce: Make a Claude transcript with a top-level `queued_command` attachment, a `queue-operation` enqueue with the same text, and a later user message with the same text. Run `navigate save`. The text appears twice. Remove the `queue-operation` record: the attachment text does not appear at all.
- Expected: Keep the text of `attachment` of type `queued_command` (from its prompt) once, in order; ignore `queue-operation` records. Add tests for a message sent while work runs, with and without a later user message.

### gate-3 (P1) Codex reader matches the wrong record forms: all person text is doubled and dialog answers are lost

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:454-473` (`response_item` `message` with role `user`), `src/loop/navigate/talk.rs:491-507` (`event_msg` `user_message`), `src/loop/navigate/talk.rs:474-490` and `508-515` (no `function_call_output` reader; `event_msg` `request_user_input` is not a real form)
- Problem: Real Codex transcripts store each person message twice with the same timestamp and text: `response_item` `payload.type = "message"`, `role = "user"` and `event_msg` `payload.type = "user_message"` (checked on 888 local files by keys, hashes and timestamps). The reader adds both, so every person message appears twice. Also Codex dialog answers are in the `function_call_output` `output` JSON key `answers` of a `request_user_input` call; no `function_call_output` is read, and the `event_msg` `request_user_input` branch was found in none of the local files. The made-transcript probe had `codex person one` twice, `Q?` with options as a work line, and no answer `A!`.
- Reproduce: Make a Codex transcript with a `response_item` user message, an `event_msg` user message with the same text and time, a `function_call` `request_user_input` with questions, and its `function_call_output` with `output` JSON `answers`. Run `navigate save` with a scratch `CODEX_HOME` and state home. The person text appears twice and the answer is absent.
- Expected: One text for each person message (read one canonical record form or join the copy); keep the answer texts from the `request_user_input` output with the question and options before them, and drop the rest of that result. Add made-transcript tests.

### gate-4 (P1) Work entries hold whole commands and several lines, not one description line (T3)

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:260-270` (`claude_work` checks `command` before `description` and falls back to full `questions` JSON), `src/loop/navigate/talk.rs:419-431` (`command_text` returns the full `cmd`/`CommandLine`), `src/loop/navigate/talk.rs:474-488`, `565-581`, `607-620`, `633-645` (tool calls of one run are joined with newlines)
- Problem: Contract item 1 says each run of tool calls becomes one work line with the command description or the tool name and file name. The reader chooses the full command before the description, uses full Codex/Agv command arguments, and joins several calls with newlines. The made-transcript probe with a Bash call that had `description: "List project files"` wrote a 12607-character multi-line `Bash: LONG COMMAND...` entry; the Codex probe wrote 7105 characters and the Antigravity probe 5615 characters although `toolSummary` was `List agy files`. In the snapshotted real talk, 442 work entries sum to 403 KB of 883 KB; the longest is 9789 characters, 124 are over 1000 and 8 over 5000.
- Reproduce: Make a Claude transcript with a tool call that has `description` and a long `command`; a Codex `exec_command` with a long `cmd`; and an Antigravity `run_command` with `toolSummary` and a long `CommandLine`. Run `navigate save`. Each work entry contains the full command and is not one line.
- Expected: Show the command description (for example Claude `description` and Antigravity `toolSummary`), else the tool name and file name; one line for each run of tool calls between two texts, with no full command text. Add made-transcript tests for all three agents.

### gate-5 (P2) Entry order breaks when timestamps are equal

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:330,359,402,410,471,500,514,552,560,575` (some text events use `order = line_no`) and `343,379,390,576` (block work events use `line_no * 100 + block_index`), sorted at `598` and `649`
- Problem: Contract item 1 orders entries by time, then by line in the file. Mixing `line_no` and `line_no * 100 + block_index` breaks that order when two records share a second. The probe with a question line and an answer line at `09:04:00` printed the person answer before the `AskUserQuestion` work line, although the question record was earlier in the file. The same cause can put a user string line before an assistant tool block on an earlier line.
- Reproduce: Make a Claude transcript where an assistant `AskUserQuestion` record and the following user `tool_result` record have the same timestamp. Run `navigate save`. The talk has `## 09:04 person` answer before `## 09:04 work` question.
- Expected: Use one order key (record line, then block position within the line) for every event, so equal times stay in file order and the question and options come before its answer. Add a test with equal timestamps.

### gate-6 (P2) Register rules are not met: `started` ignored, new session counted in its own talk, role sessions registered

- Kind: normal use
- Where: `src/loop/navigate/save.rs:2054-2079` (`register_current` reads only the current agent session, needs a found transcript, and does not check the loop role marker), `src/loop/navigate/talk.rs:773-793` (`registered` reads only `sessions`, never `started`), `src/loop/navigate.rs:2265-2271` and `src/loop/navigate/save.rs:2392-2395` (current session is registered and its talk written before `section` runs)
- Problem: Contract item 2 says the session ID in `started` counts as a registered session and sessions of loop roles are never registered. Item 4 says the current session counts only when it was registered before the command ran. Probe A: a fresh state dir with `started = claude:c2`, a c2 transcript and a new c3 session running `load --talk all` wrote only `claude:c3` to `sessions` and loaded only c3's own first line; c2 was absent. Probe with s1 already registered and new s2 running `navigate --talk` listed s2's talk file with its own first line. A probe run with `BLT_LOOP_SUPERVISED=1` registered its session, so a loop role session is not excluded.
- Reproduce: Put `claude:c2` in `started` with no `sessions` file and a c2 transcript; run `navigate load --talk all` in a new c3 session with a c3 transcript. `sessions` contains only c3 and `- ...c3.md` is listed; c2 is not. With `BLT_LOOP_SUPERVISED=1` and `CLAUDECODE=1` plus `CLAUDE_CODE_SESSION_ID`, run `navigate save`: the role session is registered.
- Expected: Build the registered list with the `started` ID first (find its transcript by ID if needed); snapshot that list before adding the current session for talk selection, so a new session gets the talk before it and a compacted session with an already registered ID counts; never register a loop role session (`BLT_LOOP_SUPERVISED=1` or the loop role marker). Add tests for `started`, new session, compacted session and role session.

### gate-7 (P2) Required lines for missing sessions and agents without a reader are never printed

- Kind: normal use
- Where: `src/loop/navigate/save.rs:2055-2075` (returns early for an agent outside claude/codex/agy or when no transcript is found), `src/loop/navigate/talk.rs:852-892` (`section` has no registered-session checks or missing lines)
- Problem: Contract item 5 requires one line for each registered session with no transcript and no talk file, or whose agent has no reader, with agent, ID and what is missing. The section code never prints such lines, and registration never records a session without a found transcript or an unsupported agent. Probe B put `opencode:o1` and `claude:missing` with missing transcript paths in `sessions`; `load --talk all` printed only `Talk: none`.
- Reproduce: Write those two rows to `sessions` in a scratch state dir, then run `navigate load --talk all` from a project. The output has no line naming `opencode:o1` or `claude:missing`.
- Expected: Keep registrations even when the transcript is missing or the agent has no reader (with the known path or empty path), and have `section` print one line per such registered session with no transcript and no talk file, or no reader, naming agent, ID and the missing item. Add tests for missing transcript with and without a talk file, and for an agent with no reader.

### gate-8 (P2) Cross-session records are not kept once on save or start, and `navigate --talk` does not refresh registered talks

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:795-820` (`write_session` uses a fresh `seen` set), `src/loop/navigate/talk.rs:822-850` (`write_registered` shares `seen` in register order), `src/loop/navigate/save.rs:2299-2300` (`save` calls `write_session`), `src/loop/navigate.rs:2265-2271` (`start` calls only `register_current`)
- Problem: Contract item 1 says a record ID copied into two registered sessions stays only in the talk of the session first in the register. Contract item 3 says each command that loads a talk writes talk files again for every registered session whose transcript is there. Probe stateD gave uuid `shared-1` to sessions sA and sB, then ran `navigate save` for sA and sB: both talk files contained `shared old`. `write_registered` would remove it from sB, but `save` and `start` use `write_session` with a fresh set and keep the copy. `start` (`navigate --talk`) also never calls `write_registered`, so another registered session's transcript is not refreshed.
- Reproduce: Make two Claude transcripts with one common uuid and one own message each. Register and save the first, then save the second. Both talk files contain the common text.
- Expected: Render talk files in register order with one shared seen-ID set from every command that writes talks (`save`, `navigate --talk`, `load`), and rewrite all registered sessions whose transcript exists on every load of a talk. Add tests for a shared ID over two sessions, edited records with new IDs and refresh on `navigate --talk`.

### gate-9 (P2) `load_talk` setting changes plain `navigate` output

- Kind: normal use
- Where: `src/loop/navigate.rs:2734-2743` (`talk_option` reads `navigator_load_talk` for both `start` and `load`), called from `start` at `2268`
- Problem: Contract item 4 says the setting makes `navigate load` with no `--talk` give that talk, and with no setting and no `--talk` both commands work as today. The architecture also applies the setting only to `navigate load`. Probe: loop file `"load_talk": "1d"` plus plain `navigate` with no `--talk` printed a `--- talk ---` section; plain `navigate` must stay as today.
- Reproduce: Write the loop file setting for the project root, then run `blt-loop navigate`. The output contains `--- talk ---` and `Talk: ...`.
- Expected: Apply `load_talk` only to `navigate load` when `--talk` has no value; plain `navigate` prints a talk section only with `--talk` (or its value from the setting through `--talk`). Add tests for the setting with `navigate` and `navigate load`.

### gate-10 (P2) Same-day file order is wrong and selection includes unregistered talk files

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:695-744` (`files_in` sorts by day, then the full first `##` header string, then full path; no register filter), `src/loop/navigate/talk.rs:852-892` (`section` uses all files under `talks/`)
- Problem: Contract item 4 orders files of one day by their first entry, then by session ID, from registered sessions only. The code compares the header text `## HH:MM speaker`, so speaker text decides before session ID, and the path includes agent before ID. Probe stateC with `2026-01-07-claude-a.md` starting `## 10:00 person` and `2026-01-07-claude-z.md` starting `## 10:00 navigator` listed z before a; expected a then z by session ID. Those files had no registered sessions and were still listed; contract says selection is from registered sessions.
- Reproduce: Put two talk files on one day with equal first time and different speakers or agents, one with session a and one with z, and no `sessions` rows; run `navigate load --talk all`. The order is by header text and both unregistered files are listed.
- Expected: Sort same-day files by first entry (time and entry position), then session ID (not agent/header text), and select files only for registered sessions. Add a test for two sessions on one day and for an unregistered file.

### gate-11 (P2) Talk section lacks required frame text and comes after the `Next:` line with no saved state

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:872-881` (frame says only `Read all files.`; list has no read-whole/in-parts instruction), `src/loop/navigate/save.rs:2423-2427` (`no_saved_states()` prints `Next:` before `talk::section`)
- Problem: Contract item 5 requires the frame to say: read all files; when the context cannot hold all, read from the newest day back as far as it fits, and know that the older days are there; the files are to be read whole, in parts. Those sentences are missing from the output. Contract item 5 also puts the talk section before what to do now. Probe stateA with no saved state produced `No saved navigator states.`, then `Next: blt-loop navigate save`, then `--- talk ---`.
- Reproduce: Run `navigate load --talk 1d` in a project with a talk file and no saved state. The output has the `Next: blt-loop navigate save` line before the talk section, and the frame lacks the newest-part fallback sentence.
- Expected: Print the full required Basic English frame and the sentence to read the files whole, in parts; print the talk section before `Next:`/what to do now, and never print talk text. Add tests for the frame text and output order.

### gate-12 (P2) Compaction point in the navigator role names two commands (T5)

- Kind: normal use
- Where: `loop/roles/navigator.md:71-76` (`After a compaction ... run blt-loop navigate again ... Use blt-loop navigate --talk ...`)
- Problem: Contract item 7 says the compaction point names `navigate --talk` and still says to put the rule in the summary. The role text still tells the navigator to run `navigate` first and only later adds `navigate --talk`, so it names two commands. The snapshot tests also still expect the old role text.
- Reproduce: Read `loop/roles/navigator.md` lines 71-76. The same paragraph contains `run {{LOOP}} navigate again` and `Use {{LOOP}} navigate --talk`.
- Expected: The compaction point names `{{LOOP}} navigate --talk` as the command to run after a compaction and keeps the sentence to put the rule in the summary; the new-session point names `{{LOOP}} navigate load --talk`. Update the snapshots and role tests. Update the text in Basic English.

### gate-13 (P2) Help of `navigate` and `navigate load` does not name `--talk`

- Kind: normal use
- Where: `src/loop/help.rs:35` (`NAVIGATE_USAGE`), `src/loop/help.rs:398-401` (`navigate load` usage)
- Problem: Contract item 8 requires the help of `navigate` and `navigate load`. The diff does not touch `help.rs`; `--talk [Nd|all]` and the `load_talk` setting do not appear in the usage of either command.
- Reproduce: Run `blt-loop navigate --help` and `blt-loop navigate load --help`; neither shows `--talk` or `load_talk`.
- Expected: Add short Basic English help to `navigate` and `navigate load` for `--talk [Nd|all]`, the setting, and the default; update snapshots and add a help check.

### gate-14 (P2) Required tests are missing; six contract-point mutants pass (T4)

- Kind: normal use
- Where: `src/loop/navigate/talk.rs:906-989` (only three contains-style unit tests), `tests/cli.rs` (no test names `--talk`, `load_talk`, talk files, register or rights)
- Problem: The Done-when list requires many tests, but none covers CLI `--talk`, setting, talk files, register, missing transcripts, output frame/order or time zones. In an isolated copy, one mutant per behavior point all passed the nearest existing test:
  - Point 1 talk text: dropping slash arguments (`slash` returns only `/{name}`) passed `cargo test -q talk::tests` (exit 0).
  - Point 2 register: removing `register_current` from `load_state` passed `cargo test -q --test cli loop_navigator_save_and_load_claude_session -- --exact` (exit 0).
  - Point 3 talk files: changing talk file mode 0600 to 0644 passed the same CLI test (exit 0).
  - Point 4 option/setting: changing `--talk` default in `parse_option(None)` from 1 day to 7 days passed `cargo test -q talk::tests` (exit 0).
  - Point 5 output: deleting the `Older day` line passed `cargo test -q talk::tests` (exit 0).
  - Point 6 not saved twice: adding array `tool_result` text blocks as person text passed `cargo test -q talk::tests` (exit 0).
- Reproduce: In an isolated copy apply each change and run the named test. Each exits 0. No CLI test runs `navigate --talk`, `navigate load --talk` or `save` with talk assertions.
- Expected: Add made-transcript and CLI tests for every item of Done when: byte-for-byte words of both speakers for Claude, Codex and Antigravity, queued message, compaction, dialog answers with question and options, paste, slash args, duplicate ID in one transcript and two sessions, edited/repeated new ID, partial reply, one work line, exclusions, two `TZ` values and summer time; save register/rights/prune; `started`; read file not in talk; all `--talk` choices and setting cases; missing transcript with and without talk file; no-reader agent; day gaps; same-day order; current session after compaction and new session; order and frame; loop file check; help/role/README/snapshots. Each mutant above must fail its test.

### gate-15 (P1) The full test suite fails and the handoff claims it passed

- Kind: normal use
- Where: `tests/loop_prompts.rs` snapshots and `tests/loop_prompts/prompts.rs:421`, claimed in `.blt/docs/433d1b8d15/review/round-01/handoff.md` (`Full suite: cargo test -q passed 1038 tests`)
- Problem: `cargo test -q` exits 101: `loop_prompts` and `prompts::all_prompt_sources_have_snapshot_output` fail (21 passed, 2 failed). The expected snapshots contain the old navigator role text without the two new sentences in `loop/roles/navigator.md`. The other test targets pass: 14 lib, 126 `blt-loop`, 1039 `tests/cli.rs` passed with 1 ignored. The handoff says the full suite passed, which is false on the handoff code.
- Reproduce: Run `cargo test -q` in `/config/workspace/Billet-b286`. It exits 101 with the two `loop_prompts` failures; `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings` and the Windows-target clippy command exit 0.
- Expected: Update all snapshots for the final role, help and text, run the full README gates (`cargo fmt`, both clippy commands, full test suite) after the last edit, and put the real commands and counts in the handoff.

### gate-16 (P3) The handoff does not name the channel test that failed once and gives no cause (T6)

- Kind: normal use
- Where: `.blt/docs/433d1b8d15/review/round-01/handoff.md`, `Checks run` and `Evidence` (`Full suite` row); `tests/cli.rs:83901`, `84807` are the two channel concurrency/lock tests
- Problem: The handoff says one unrelated channel concurrency test failed once on a lock race and passed when rerun alone, but names no test and gives no cause or evidence that the new code did not cause it. Running `loop_navigator_channel_concurrency_wait_race_malformed_and_no_commit` 5 times and `loop_navigator_channel_listen_lock_two_waits_and_always_next` 3 times all exited 0; the full `tests/cli.rs` target also passed 1039 with 1 ignored. The claim cannot be checked without the test name.
- Reproduce: Read the handoff `Checks run`; no test name is present. Run the two channel tests named above; all pass here.
- Expected: Name the exact test and failure in the handoff, state whether the new code or the old test is the cause (or that it is an old known race with a link), and run the full suite passing.

### gate-17 (P2) An unreadable or missing transcript makes talk refresh fail silently and skip later sessions

- Kind: forced failure
- Where: `src/loop/navigate/save.rs:2393-2395` (`let _ = register_current(...)`, `let _ = talk::write_registered(...)`), `src/loop/navigate.rs:2266` (`let _ = save::register_current(...)`), `src/loop/navigate/talk.rs:822-850` (`write_registered` returns on the first transcript read error)
- Problem: `write_registered` stops at the first unreadable transcript and returns an error; `load_state` discards it. Probe stateE put an unreadable `bad` transcript first and a valid `good` transcript second in `sessions`; `navigate load --talk all` exited 0 with empty stderr, created no talk files, printed `Talk: none`, and never wrote the valid session. Contract item 3 says each command that loads a talk writes files for every registered session whose transcript is there; contract item 5 has a line for a missing session. The same silent `let _` ignores failures from registering the current session on start/load.
- Reproduce: `chmod 000` a registered session's transcript, put it first in `sessions` before a valid session, run `navigate load --talk all`. Exit is 0, stderr is empty, and the valid session has no talk file.
- Expected: Handle a missing or unreadable transcript per session (the required missing line; or an error message that names the file) and continue writing the other registered sessions; do not ignore errors from register or talk writes. Add tests for unreadable and missing transcripts with and without existing talk files.

## Verified claims

### Gates and handoff checks

- `cargo fmt --all -- --check`: passed (exit 0).
- `cargo clippy --locked --all-targets -- -D warnings`: passed (exit 0).
- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: passed (exit 0).
- `cargo test -q`: failed (exit 101); `14` lib passed, `126` blt-loop passed, `1039` cli passed with `1` ignored, `loop_prompts` `21` passed and `2` failed (`loop_prompts`, `prompts::all_prompt_sources_have_snapshot_output`) -> gate-15. `cargo test -q talk::tests`: 3 passed. The three save/load CLI tests for Claude, Codex and Agy pass, as do the existing save state tests, but none asserts talk files, register or `--talk`.
- Read `git diff main --` for the five modified files and read all of `src/loop/navigate/talk.rs`: no code comments in the added Rust; no hook, no change to `blt start` or `src/commands.rs`; no change to `N.txt` rendering; no change to notes or repository files (probes and the existing `tree_bytes_b23` assertion in the save test agree). Basic English in the README and role text is short; the role text is wrong per gate-12 and help is missing per gate-13.
- Handoff claims checked: `cargo fmt`/clippy passed; full suite claim false (gate-15); "save writes talk files with rights" true by probe (navigator state dir 0700, talks 0700, files 0600, sessions 0600; existing `prune_saved` only removes numbered `.txt`), but no test covers it (gate-14); "talk selection handles ... deterministic same-day ordering" false (gate-10); "record IDs ... across registered sessions" only true on `load` (`write_registered`), false on `save`/`start` (gate-8); "no comments" true; historical fault-test proof before the answer fallback is not reproducible from the current tree and no test records it.
- Handoff "Contract notes": CA1 partially true for Claude (answer text kept, string tool result dropped), false for Codex answers (gate-3); CA2 true for duplicate IDs within one transcript (probe c1 skipped the second `a3`) and new-ID edits/partial replies (probe c1 kept both), false for cross-session on save/start (gate-8) and equal-time order (gate-5); CA3 true that `save` registers and writes talk files, false for `started`, current-session timing and role sessions (gate-6); CA4 false (gate-10).

### Contract audit CA1-CA4

- CA1: read `parse_claude` answer branch at `talk.rs:349-360`; made transcript c1 kept `answer text` as person and dropped `SECRET TOOL RESULT` for a string tool result. Codex `request_user_input` answers are not read (probe x1: `A!` absent) -> gate-3. Antigravity has no known dialog form. Mutant M6 (keeping array `tool_result` text) passed the tests -> gate-14.
- CA2: probe c1: second `uuid: a3` skipped (`duplicate id version` absent), two versions with new IDs `a3`/`a4` both kept (`partial reply` twice), partial reply stayed. Probe c2: record order at equal timestamps is wrong -> gate-5. Cross-session copy appears in both sessions after `save` -> gate-8. Side-chain skip read at `talk.rs:199-205` (`isSidechain`/`is_sidechain`), no test -> gate-14.
- CA3: probe save state: `sessions` row `claude:s1\t/path`, talk files per day `2026-12-22-claude-s1.md`, `2026-12-23-claude-s1.md`; directory modes 700, file modes 600; `prune_saved` at `save.rs:2172-2182` removes only numbered `.txt`. `started` ignored, role session registered, current session counted before registration -> gate-6.
- CA4: probe stateC: two same-day files with first entries `10:00 person` (session a) and `10:00 navigator` (session z) listed z before a -> gate-10. No valid test exists.

### Full-round probe categories

- files: missing, unreadable, not made by the tool, empty: `checked by a probe` — missing and unreadable transcripts in `sessions` give no talk files for the valid session after them and no output error (gate-17); missing transcript/no-reader entries give no required line (gate-7); empty transcript is refused by the existing save test; talk files with date prefix in `talks/` are read even without a register row (gate-10); talk directory and files get modes 700/600 in a save probe; a state directory without talk files gives `Talk: none`.
- a tool or command failing in the middle of a change: all or nothing: `checked by a probe` — `register` writes `.sessions.tmp.<pid>` and renames it, and 5 pairs of concurrent saves left a whole two-row `sessions` file every time; `write_registered` stops at the first unreadable transcript and `load`/`start` ignore the error, so talk refresh is partial and silent (gate-17); talk files are opened with truncate and no temp rename (read at `talk.rs:665-678`), so a killed write can leave a partial talk file until a later rewrite.
- parallel work: other loops, other issues changing main: `checked by a probe` — 5 concurrent pairs of `navigate save` for two sessions produced a whole, valid `sessions` file with both rows each time; no main or worktree change is made by this feature (state is under `XDG_STATE_HOME` per root hash, checked in the probes); other issues changing main do not touch transcripts or state. Architecture accepts a lost concurrent register add that the next command re-adds; not reproduced here.
- the repository: submodules, nested checkouts, renames, long histories: `not used here, because` this change reads transcript files and writes the navigator state directory; it does not read Git objects, submodules, checkouts, renames or history (project root is only hashed for the state path). Probes wrote under scratch XDG state and left the project tree unchanged.
- the system: another OS, another git version, long paths, a file system that ignores letter case: `checked by a probe` for local time and summer time on Linux with `TZ=America/New_York`: `2026-03-08T06:30:00Z` became `01:30` and `07:30:00Z` became `03:30` on day `2026-03-08` (correct DST change); `not used here, because` the feature runs no Git commands; other OS, long paths and case-insensitive file systems are in "Not verified".
- a run started again or stopped in the middle: `not used here, because` the feature has no resumable run: `register` uses temp+rename so a stopped register leaves an unused temp file, talk files are rewritten on the next save/load when the transcript is there, and there is no lock/journal state; a stopped talk write can leave a partial file as noted in gate-17.

### Mutants

Mutants ran only in the isolated copy `/config/workspace/Billet/tmp/gate-b286/mutant` (removed after), one product change at a time, each with only the nearest test for that point. All six survived (no test caught them), which is gate-14:

- Point 1 talk text: `slash` drops arguments -> `cargo test -q talk::tests` exit 0 (survived).
- Point 2 register: remove `register_current` from `load_state` -> `cargo test -q --test cli loop_navigator_save_and_load_claude_session -- --exact` exit 0 (survived).
- Point 3 talk files: `write_file` mode 0600 -> 0644 -> same CLI test exit 0 (survived).
- Point 4 option/setting: `parse_option(None)` Days(1) -> Days(7) -> `cargo test -q talk::tests` exit 0 (survived).
- Point 5 output: remove the `Older day` line -> `cargo test -q talk::tests` exit 0 (survived).
- Point 6 not saved twice: add array `tool_result` text blocks as person text -> `cargo test -q talk::tests` exit 0 (survived).
- Points without mutants: `load_talk` config validation in `src/loop/config.rs:770-785` (configuration, read only; accepts `Nd` with N >= 1 and `all`, rejects other values; no test -> gate-14), help/README/role/snapshots (documents and text need none), and no-hook/no-`blt`/no-notes constraints (checked by diff and existing tests).

## Not verified

- Native Windows and macOS runs. By code reading `local_parts` at `talk.rs:100-140` uses `localtime_r` only under `#[cfg(unix)]`; the fallback on non-Unix returns UTC from the epoch, so local times and days would be UTC on Windows. Confirm with a Windows run.
- A file system that ignores letter case (two session IDs differing only by case map to one talk file name) and very long state paths were not tested. Confirm on such a file system.
- A lost concurrent `register` update: architecture allows it, and the 5 probe pairs did not reproduce it; a lost entry is expected to return on the next command of that session. Confirm with a slowed or forced overlap.
- `--talk` with an invalid or zero value prints a generic unknown-command or saved-state error because `parse_option` returns `None`; not reported as a separate finding. Confirm the desired error text with the contract author.
- The historical fault-test proof in the handoff (before the answer fallback) cannot be rerun from the current tree; no artifact or test records it.
- Real Codex and Antigravity transcripts were inspected for structure only (types, keys, counts, timestamps, hashes), not message text, per the navigator note; real Claude transcript words were not printed.
