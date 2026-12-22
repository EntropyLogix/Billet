# Contract audit: B247

## Verdict

changes needed

## Findings

Check of the last audit (contract hash `d0f5cb581d80a1b0`, now `df66c9204501faeb`):

- CA1 fixed: a cross-notebook topic or chapter move "refuses with `cannot move with cross-notebook thread link` when an existing or newly created `moved_to` thread redirect would have one endpoint in each notebook", and "Every stored `moved_to` link therefore remains in one notebook". Tests: "thread-link refusal with an open source thread, chapter refusal for an outside redirect". The `thread_ids` owner map is still not named; see CA2.
- CA2 fixed: "the wait prints nothing for that record, releases both locks again and resumes polling ... It does not exit merely because another reader won the race." Test: "the wait reader-race retry and lock release".

### CA1 (P2) Addresses printed for shared records have no `shared:` prefix rule

- Where: contract "Commands and output", fourth point ("so `show` and `close thread` keep their local display, number reservation and `Next:` behavior"); architecture "Decisions", sixth point (same text).
- Problem: This new text keeps today's `Next:` lines for records in the shared notebook. Today's lines print a bare address. `close thread` on a redirected thread prints `Next: <loop> navigate close thread TO.Tn` (`src/loop/navigate/edits.rs:128-137`, `next` at `src/loop/navigate.rs:419-421`). Labels in `show` and move logs come from `thread_label` (`src/loop/navigate.rs:823-830`) with no scope. The contract says "An unprefixed address keeps project notes". So for a shared thread, the printed `Next:` command acts on the project notebook: it closes a different thread or gives a wrong refusal. The same gap is in every other `Next:` line, label and log line that names a shared chapter, topic, decision or thread. No rule and no test says how output names shared records.
- Reproduce: Read the fourth point and the rule "An unprefixed address keeps project notes" in the first point of "Commands and output". Then read `edits.rs:128-137` and `navigate.rs:419-421`, `823-830`.
- Expected: The contract says that every address printed for a shared record (labels in `show`, move and edit logs, `Next:` lines, start/load shared section) carries the `shared:` prefix, and that project output stays byte-for-byte unchanged. A test proves `close thread shared:TO.Tn` on a thread redirected in the shared notebook prints a `Next:` line with `shared:`, and that running it closes the shared thread.

### CA2 (P3) Moved thread owners and an outbound redirect test

- Where: contract "Commands and output", fourth point; "Atomicity, compatibility and tests", third point.
- Problem: `Meta.thread_ids` (`src/loop/navigate/model.rs:131`, `149-187`) maps thread IDs to owner IDs, and `rename_chapter` uses it for conflicts (`src/loop/navigate/edits.rs:925-937`). It is per notebook. The contract does not say that a cross-notebook chapter move takes owners of moved threads to the destination meta under the new numbers. The test list has "chapter refusal for an outside redirect" (link into the chapter) but no test for a moved closed thread whose `moved_to` points to a chapter that stays.
- Reproduce: Read `model.rs:149-187` and `edits.rs:905-955`, then the fourth point.
- Expected: The contract says where `thread_ids` entries of moved threads go, and a test proves the refusal for a redirect out of a moved chapter.

## Sources

- Contract: `blt show B247` (hash `df66c9204501faeb`); last audit: `contract-audit-prev.md` (hash `d0f5cb581d80a1b0`).
- Architecture: `.blt/docs/97838e214c/architecture.md`.
- Code read: `src/loop/navigate/edits.rs` (close redirect 118-140, `rename_chapter` 905-955, `move_topic` 1242-1345), `src/loop/navigate/model.rs` (`Meta` 123-187), `src/loop/navigate.rs` (`next` 419-421, `thread_label` 823-830).
- AGENTS.md and project memory.

## Not verified

- I did not run or probe the code. All findings come from reading the contract, the architecture and the code above.
- I checked only the fixes of the last audit and the text that changed; in text that did not change I found no P1.
