# Contract audit: B286

## Verdict

changes needed

## Findings

### CA1 (P1) Question dialog answers conflict with the tool-result exclusion

- Owner: architect
- Where: Contract item 1, the kept-text list and the "Not in it" list
- Problem: The contract requires an answer in a question dialog to be kept, then says that tool results are not kept. In Claude transcripts a question answer is represented inside a user `tool_result` block. The renderer cannot satisfy both rules or know which part of that block is allowed.
- Reproduce: Make a Claude transcript with an assistant question tool call, a user `tool_result` containing the answer, and a following assistant text reply. Apply the item 1 rules. Keeping the block violates the tool-result rule. Dropping it loses the required person text.
- Expected: State that the answer text from the supported question-dialog record is kept byte for byte, while its tool metadata and every other tool result are dropped. Name the equivalent record forms for Codex and Antigravity if they are in scope, and add this case to the renderer tests.

### CA2 (P1) Retries, edits, forks, and interrupted replies have no record rule

- Owner: architect
- Where: Contract item 1, "every text ... in order" and the dropped side-chain rule
- Problem: Transcripts contain retries, edited or repeated deliveries, fork or resume records, and partial replies after an interruption. The contract does not say whether each record is a separate text, which edited version wins, how forked records are ordered, or whether an interrupted partial reply is kept. A renderer therefore cannot prove both byte-for-byte retention and the required removal of side chains.
- Reproduce: Make a transcript with two deliveries of one person message, two versions of one assistant message ID, a fork marker, and an interrupted assistant reply. Run the renderer. Keeping all records can duplicate an edited message or include a fork. Selecting one record can lose text that the contract says to keep.
- Expected: Define the canonical record and ordering rules for retries, edits, resumed and forked sessions, and interrupted replies for each supported agent. Add tests for those rules. The trial script currently deduplicates some records, but that behavior is not part of this contract.

### CA3 (P2) Saving first leaves the session out of the register

- Owner: architect
- Where: Contract items 2 and 3
- Problem: Item 2 registers sessions only in `navigate` and `navigate load`, while item 3 says `navigate save` writes the current session's talk files. A valid first command of a navigator session can be `navigate save`. It can create a talk file without adding that session to the register, so a later `--talk` cannot discover the file. The register file format, identity key, duplicate handling, and concurrent update rule are also unspecified.
- Reproduce: Use a fresh navigator state directory and a valid current transcript. Run `navigate save` before `navigate` or `navigate load`, then start a new session and run `navigate load --talk all`. The file written by `save` is not associated with any registered session under item 2.
- Expected: Specify that `save` registers the current session, or state and enforce that registration must happen first. Define the register file format, the session identity used for idempotence, path changes, and atomic updates so "once per session" is testable.

### CA4 (P2) Same-day sessions have no deterministic load order

- Owner: architect
- Where: Contract items 1, 3 and 4
- Problem: A talk file is made for each local day and registered session. `Nd` loads files from all sessions, oldest day first, but the contract gives no tie-break for multiple sessions on the same day. The required in-order talk and reproducible snapshots therefore have no defined order.
- Reproduce: Register two sessions whose talks both contain 2026-12-23 files, then run `navigate load --talk 1d`. Both files qualify and have the same day. The contract does not decide whether registration order, session ID, transcript order, or filesystem order comes first.
- Expected: Define a stable order for files sharing a day, such as registration order with a session-ID tie-break, and test two sessions on one local day.

## Sources

- `blt show B286`
- `.blt/docs/433d1b8d15/architecture.md`
- `.blt/docs/433d1b8d15/questions/01-architect.md`
- `src/loop/navigate/save.rs` existing Claude, Codex and Antigravity readers
- `tmp/talk/trial.py` record filtering and queued-command extraction
- `blt show B268` dependency and affected-file notes

## Not verified

- B268 remains in review and blocks B286, so no B286 implementation or tests exist to run.
- The real transcripts were inspected only for record types, keys, counts, lengths and timestamps. No message text was printed.
