# Decision: B286, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Drop Claude compaction summaries (gate-1)

- Change: In `parse_claude`, skip user records with `isCompactSummary: true` (and compaction boundary/summary records) so they never become person text; keep text from before the compaction. Add a made-transcript Claude test with a compaction in the middle.
- Where: `src/loop/navigate/talk.rs:302-334`; tests in `src/loop/navigate/talk.rs`.
- Done when: the made-transcript test fails when `isCompactSummary` is kept as now and passes after the fix; the test asserts the pre-compaction words stay and the summary is absent.

### D2 (P1) Read Claude `queued_command` attachments, not queue logs (gate-2)

- Change: Read top-level `type: "attachment"` with `attachment.type = "queued_command"` and keep its `prompt` text once as person text; remove the `queue-operation` content path that adds queue logs and duplicates later user messages. Add tests with a message sent while work runs, with and without a later user message.
- Where: `src/loop/navigate/talk.rs:306-319`, `408-412`.
- Done when: the attachment text is kept once byte for byte; a `queue-operation` record alone adds no talk text; the test fails on the current code and on the removed duplicate path, and passes after the fix.

### D3 (P1) Match real Codex records: one person text per message and keep dialog answers (gate-3)

- Change: Do not add both `response_item` `message` role `user` and `event_msg` `user_message` for one person message; keep one copy. Read `request_user_input` answers from the `function_call_output` `output` JSON `answers` key as person text, with the question and options before the answer, and drop the rest of the result. Add made-transcript Codex tests for the duplicate forms and for a question dialog.
- Where: `src/loop/navigate/talk.rs:454-516`.
- Done when: the Codex made transcript has `codex person one` once and the answer text once, in order after the question and options; the old output/other result text is absent; the tests fail on the current code and pass after the fix.

### D4 (P1) Make one work line per run with description or tool and file name (gate-4)

- Change: For each tool call use the command description when present (Claude `description`, Antigravity `toolSummary`/description field), else the tool name and file name; do not use full command/arguments or full questions JSON as the work text. Put all calls of one run between two texts on one work line (no newlines in the work text). Apply to Claude, Codex and Antigravity. Add made-transcript tests for the long command cases and for a run of several calls.
- Where: `src/loop/navigate/talk.rs:260-270`, `419-431`, `474-488`, `565-581`, `607-620`, `633-645`.
- Done when: the probes with a long `command`/`cmd`/`CommandLine` and a `description`/`toolSummary` show one short line with the description, the long command is absent, several calls in one run are one line, and the tests fail on the current code and pass after the fix.

### D5 (P2) Use one line order key for equal timestamps (gate-5)

- Change: Give every event a single order key based on record line and block position (for example `line_no` plus a block sub-key), not a mix of `line_no` and `line_no * 100 + block_index`; sort events by time then this key. Add a test with a question record and its answer at the same timestamp.
- Where: `src/loop/navigate/talk.rs:302-416`, `433-588`, `598`, `649`.
- Done when: the equal-timestamp probe prints the `AskUserQuestion` work line and its options before the answer, file order is kept for equal times, and the test fails on the current code.

### D6 (P2) Follow all register rules: `started`, current timing and role sessions (gate-6)

- Change: Seed the register with the `started` session ID first (find its transcript by ID if the stored/known path is missing), keep one row per `AGENT:ID` in registration order and replace a new path in place. Build the talk selection from the set that was registered before the command ran; add the current session only after the selection, so a new session does not get its own first line and a compacted session with an already registered ID does count. Never register a session of a loop role (`BLT_LOOP_SUPERVISED=1` or the loop role marker); the register file stays whole by temp file and rename. Add tests for `started`, new session, compacted session, role session and path replacement.
- Where: `src/loop/navigate/save.rs:2054-2079`, `src/loop/navigate/talk.rs:746-793`, `src/loop/navigate.rs:2265-2271`, `src/loop/navigate/save.rs:2392-2395`.
- Done when: the `started = claude:c2` probe with a new c3 session lists and loads c2's talk, not c3's own first line; after compaction the same session's talk counts; a `BLT_LOOP_SUPERVISED=1` session is absent from `sessions`; tests fail on the current code.

### D7 (P2) Print a line for each missing/no-reader registered session (gate-7)

- Change: Keep registrations for sessions whose transcript is missing or whose agent has no reader (with the known path or an empty path). In `section`, print one Basic English line for each registered session with no transcript and no talk file, or whose agent has no reader, naming agent, ID and what is missing. Add tests for missing transcript with and without a talk file and for an agent with no reader.
- Where: `src/loop/navigate/save.rs:2055-2075`, `src/loop/navigate/talk.rs:852-892`.
- Done when: Probe B prints one line for `opencode:o1` (no reader) and one for `claude:missing` (no transcript and no talk file); a missing transcript with an existing talk file has no missing line; the tests fail on the current code.

### D8 (P2) Keep copied record IDs once over all registered sessions and refresh all talks on load (gate-8)

- Change: Use one shared seen-ID set in register order for every talk write path (`save`, `navigate --talk`, `load`), so a copied record stays only in the first registered session's talk; `navigate --talk` also rewrites talk files again for every registered session whose transcript is there. Add tests for one common UUID in two sessions on save and on `navigate --talk`, and for refresh of another session's changed transcript.
- Where: `src/loop/navigate/talk.rs:795-850`, `src/loop/navigate/save.rs:2299-2300`, `src/loop/navigate.rs:2265-2271`.
- Done when: the stateD probe leaves `shared old` in sA's talk only after both saves; `navigate --talk` rewrites a changed second session's file; the tests fail on the current code.

### D9 (P2) Apply `load_talk` only to `navigate load` with no `--talk` (gate-9)

- Change: `talk_option` must read `navigator_load_talk` only for `navigate load`; plain `navigate` gets a talk section only when `--talk` is present (then its value comes from the option, else setting, else `1d`). Add tests for the setting on `navigate` and `navigate load`.
- Where: `src/loop/navigate.rs:2265-2271`, `2734-2743`.
- Done when: the `"load_talk": "1d"` probe prints no `--- talk ---` section for plain `navigate` and does print it for `navigate load`; the tests fail on the current code.

### D10 (P2) Order same-day files by first entry then session ID and select only registered sessions (gate-10)

- Change: Sort files of one day by the first entry (time and entry position), then by session ID (not by the `##` header text or agent-before-ID path), and list only talk files of registered sessions. Add a test with two sessions on one day in a fixed order and a test that an unregistered file in `talks/` is not listed.
- Where: `src/loop/navigate/talk.rs:695-744`, `852-892`.
- Done when: probe stateC lists session a before z; an unregistered file is absent; the tests fail on the current code.

### D11 (P2) Complete the talk frame and put the talk section before what to do now (gate-11)

- Change: Add the required Basic English frame sentences: read all files; when the context cannot hold all, read from the newest day back as far as it fits and know that the older days are there; read the files whole, in parts. Put the talk section before the `Next:`/what-to-do-now lines when there is no saved state, and never print talk text. Add tests for the frame and for the output order with and without a saved state.
- Where: `src/loop/navigate/talk.rs:872-881`, `src/loop/navigate/save.rs:2423-2427`.
- Done when: the no-saved-state probe shows role/notes then talk then `Next:`; the frame has the fallback and read-whole sentences; the tests fail on the current code.

### D12 (P2) Name only `navigate --talk` at the compaction point (gate-12)

- Change: In `loop/roles/navigator.md`, the compaction point runs `{{LOOP}} navigate --talk` (one command) and still says to put the rule in the summary; the new-session point stays `{{LOOP}} navigate load --talk`. Update role snapshots and role tests. Keep the text short Basic English.
- Where: `loop/roles/navigator.md:71-76`, `tests/loop_prompts.rs` snapshots, `tests/cli.rs` role assertions.
- Done when: the paragraph contains only the `navigate --talk` command for the compaction case, the snapshots pass, and the full role test passes.

### D13 (P2) Add `--talk` help to `navigate` and `navigate load` (gate-13)

- Change: Add short Basic English help for `--talk [Nd|all]`, the `load_talk` setting and default to the usage of `navigate` and `navigate load`. Update help snapshots and add a help check.
- Where: `src/loop/help.rs:35`, `398-401`.
- Done when: both help commands show `--talk [Nd|all]` and `load_talk`; snapshots pass.

### D14 (P2) Add the required tests so all six point mutants fail (gate-14)

- Change: Add made-transcript tests for Claude, Codex and Antigravity covering every Done-when case: byte-for-byte words, queued message, compaction, dialog answer with question/options, paste, slash args, ID duplicate in one transcript and two sessions, edited/repeated new ID, partial reply, one work line, exclusions, two `TZ` values and summer time; save register/rights 0700/0600/prune leaves talks; `started`; a read talk file not in the session's talk; CLI `navigate --talk` and `navigate load --talk` for `1d`, `Nd`, `all`, no value with and without setting, setting with no option, no setting and no option, no saved state, missing transcript with and without talk file, no-reader agent, day gaps, same-day fixed order, current session after compaction and in a new session, order and frame, and loop file `load_talk` check. Also update help/role/README snapshots.
- Where: `src/loop/navigate/talk.rs:906-989`, `tests/cli.rs`, `tests/loop_prompts.rs`.
- Done when: the six mutants D1-D6 name (M1 slash args, M2 load registration, M3 file mode, M4 default option, M5 older-day line, M6 array tool result) each fail a test, and `cargo test -q` passes with the new tests.

### D15 (P1) Make the full suite pass and report real gate results (gate-15)

- Change: Update the prompt snapshots for the final navigator role, help and text; run `cargo fmt --all -- --check`, both clippy commands, and the full test suite after the last edit; put the exact commands and counts in the handoff.
- Where: `tests/loop_prompts.rs` snapshots, `tests/loop_prompts/prompts.rs`, `.blt/docs/433d1b8d15/review/round-01/handoff.md`.
- Done when: `cargo test -q` exits 0 (including `loop_prompts` and `prompts::all_prompt_sources_have_snapshot_output`), and the handoff matches the run.

### D16 (P3) Name the channel test that failed once and its cause (gate-16)

- Change: In the handoff, name the exact channel concurrency test that failed once and state whether the new code or the old test is the cause; if it is an old flake, give the evidence or a link. Do not call it unrelated without a name.
- Where: `.blt/docs/433d1b8d15/review/round-01/handoff.md`, `Checks run`/`Evidence`.
- Done when: the handoff names the test and cause; the full suite passes.

### D17 (P2) Handle missing or unreadable transcripts per session and do not ignore register/talk errors (gate-17)

- Change: `write_registered` must continue with other registered sessions when one transcript is missing or unreadable (or report a named error); `load_state` and `start` must not discard errors from registering or writing talks. Missing/unreadable sessions get the required D7 line when no talk file exists. Add tests with `chmod 000` and a missing transcript, first in register order before a valid session.
- Where: `src/loop/navigate/save.rs:2393-2395`, `src/loop/navigate.rs:2266`, `src/loop/navigate/talk.rs:822-850`.
- Done when: probe stateE writes `good`'s talk file and does not exit 0 silently with `Talk: none`; the test fails on the current code.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

No contract or scope point needs a decision: all changes come from the contract of B286. The contract is not changed.

## Sources

- `.blt/docs/433d1b8d15/review/round-01/audit-gate.md`: gate-1 to gate-17.
- `blt show B286`, `.blt/docs/433d1b8d15/architecture.md`, `.blt/docs/433d1b8d15/contract-audit.md`, `.blt/docs/433d1b8d15/review/round-01/handoff.md`.
