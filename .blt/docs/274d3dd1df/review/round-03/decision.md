# Decision: B268, round 03

## Verdict

changes needed

## Changes

### D1 (lead-1, P1) Make the full test suite pass in every run

- Change: find why the second cruise run in `loop_navigator_cruise_channel_separate_listen_and_two_waits` sometimes never ends (each failed run waits the full 120 s). If product code hangs (a lock or the listen guard of the ended `cruise --wait` before it; see D3), fix the code; else fix what the test waits for. Run the full suite again after the last edit and put its result in the handoff.
- Where: `tests/cli.rs:84955-84962`; the cruise wait paths in `src/loop/cruise.rs`.
- Done when: the test passes 10 of 10 runs alone on a loaded machine, and `cargo test --locked -q` passes after the last edit.

### D2 (2-1, P1) Show what each writer has read, by its own read marks

- Change: for each writer W, `read all` or `N not read` in `navigate channel` and in the start and load `Writers:` line counts the valid messages W has not read by W's own `read` map: messages of other writers with `n > W.read[other]`, and W's own `person` messages with `n > W.read[W]`. Make this count in one place and use it for the list, the `Writers:` line and `say` (no second way to read the states).
- Where: `src/loop/navigate/channel.rs:632-660` (`read_snapshot`), `say_recipients`.
- Done when: a test from the sender's side: A says 2, B has not read: A's list and A's start show B with `2 not read`; after B reads: `read all`. Also the reverse case of 2-1 (B reads all, A has not read B): A's list shows `- A (you): ..., 3 not read` and `- B: ..., read all`.

### D3 (2-2, 2-3, P1) Do not block other commands of a writer on output, and take locks in one order

- Change: a slow or stopped stdout or stderr reader must not block `say`, `navigate channel`, `begin_listen` or the end of a listen guard of the same writer. Keep the rules of item 3 and CA3: read marks only after output succeeds, and each message goes to one wait only. For example, keep the read and mark step under its own lock, apart from the lock that guards writes of the writer's files. All cruise paths take the cruise locks and the channel lock in the same order, so two cruise readers cannot wait on each other. `inbox --wait` prints a warning for a bad file once, not at each poll, and never writes to stderr while it holds a lock that others need.
- Where: `src/loop/navigate/channel.rs:797-858` (`with_read`, `wait_unread`), `src/loop/cruise.rs` (`wait_return`, `wait_end_return`, `ended_run_read`, `emit_shared`), `src/loop/engine.rs:225,1899`.
- Done when: tests: (1) `inbox` with an unread stdout pipe and many messages; `say` of the same writer ends at once; (2) `inbox --wait` with a bad file and a piped stderr that nobody reads: one warning line only, and it returns when a valid message comes; (3) the lock order of the cruise paths, by a test with the `pause_before_end_lock` timing or by one lock order in code that a test proves.

### D4 (2-4, P1) Never overwrite a bad own state, and warn on unreadable files

- Change: when the own `WRITER.json` exists and is bad, commands do not write over it (no lost read marks or unknown fields); they warn, name the file, and the commands that need the state refuse with a `Next:` line, as `say` does for a bad own `.jsonl`. `navigate channel` reports it and does not erase it first. A `WRITER.jsonl` that exists but cannot be read gives a warning that names the file, and that writer does not show `read all`.
- Where: `src/loop/navigate/channel.rs:375-378` (`read_writer`), `439-450` (`read_state`), `780-782` (`say_as`), `874-883` (`touch_seen`).
- Done when: tests for both cases of 2-4: bad own state with marks and an unknown field stays byte for byte after `navigate channel`, `say`, `inbox`, `inbox --wait`; `chmod 000` on another writer's `.jsonl` gives the warning in `inbox` and the list.

### D5 (2-5, P2) First use means the first channel command, also in an empty channel

- Change: the last-20 rule is for the first use of a channel only. When a writer's first command (`say`, the list, a wait, start, load, `inbox`) finds 20 or fewer messages it has not read, mark first use as done then (and mark those messages as the base). A writer that joined an empty channel loses none of the messages written after it joined. A writer that joins a channel with more than 20 messages still gets the last 20 and the line at its first reading command (round-02 D8).
- Where: `src/loop/navigate/channel.rs` (`read_snapshot` `fresh`, `say_as`, `touch_seen`, `begin_listen`).
- Done when: the probe of 2-5 is a test (`founder` says first in an empty channel, then 25 replies: all 25 show, no `older` line), and the round-02 D8 tests still pass.

### D6 (2-6, P2) Check and make the channel directory

- Change: `navigate channel DIR` refuses a path that is a file; a new DIR works at once for all commands, also `cruise` and `cruise --wait` (make it, or treat a missing `DIR/channel/` as an empty channel); `navigate place DIR` refuses a DIR that overlaps the project's channel DIR (item 4).
- Where: `src/loop/navigate.rs:519-548` (`channel_dir_for_root`), `1819-1842` (`validate_channel_path`), `place`.
- Done when: tests for the three cases of 2-6.

### D7 (2-7, P2) Validate the machine ID and the `by` field

- Change: new machine IDs use 3 random characters from `a-z0-9` (architecture D2); a `machine-id` file whose value does not make a valid writer ID is refused with a clear message and a `Next:` line (no files that readers skip); `parse_message` takes only `project`, `person`, `person-through` for `by`, else it is a bad line with the warning of item 3.
- Where: `src/loop/navigate/channel.rs:166-216` (`machine_id`), `345-373` (`parse_message`).
- Done when: tests: bad `machine-id` value refused; `"by":"bogus"` gives a warning with file and line, and the read mark does not pass it; a unit test that new IDs pass `is_valid_writer_id` and use only `a-z0-9`.

### D8 (2-8, P2) Test the store on Windows too

- Change: add tests without `#[cfg(unix)]` that run the store on all systems: machine ID made once, `write_atomic` over an old file, the writer lock and the listen lock (`listening_now` while held and after release), `say_as`, `with_read` with read marks. If the code needs explicit paths for this (no global environment in tests), add them in a small way.
- Where: `src/loop/navigate/channel.rs` tests, or `tests/` without the Unix test harness.
- Done when: those tests compile for `x86_64-pc-windows-msvc` (the Windows clippy check passes with them) and pass on Linux.

### D9 (2-9, P3) Restore the rename topic usage form

- Change: `rename topic [CHAPTER.]TOPIC NEW` in `NAVIGATE_USAGE` and its snapshot.
- Where: `src/loop/help.rs:35`, `tests/snapshots/loop/navigate/place/expected.json:5`.
- Done when: the usage form matches `COMMANDS` and `src/loop/text.rs`; `loop_prompts` passes.

### D10 (2-10, P3) One place for the `older messages not shown` line

- Change: `inbox` and `inbox --wait` print `N older messages not shown` before the shown messages, as start, load and cruise do.
- Where: `src/loop/navigate/channel.rs` (`format_messages`).
- Done when: a test checks the line before the first shown message for `inbox`.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-2: an older copy of a writer's own `.jsonl` (sync tool or old Git commit) makes later messages invisible, with `read all` | Not in the contract text: item 3 speaks of a wrong clock and a file that comes later, not of a file that goes back. Not changed in this round. For the person: a later issue could make the writer never use an `n` again (keep its last `n` in its local state) and make readers warn when a file has fewer messages than their read mark. Until then the README sentence "safe to bring together" holds only for files that only grow. |

## Decided by the person

None in this round. No contract point is changed.

## Sources

- `.blt/docs/274d3dd1df/review/round-03/audit-lead.md` (lead-1, lead-2, verdicts on all findings of auditor 2)
- `.blt/docs/274d3dd1df/review/round-03/audit-2.md` (2-1 to 2-10)
- `.blt/docs/274d3dd1df/review/round-03/handoff.md`
- `.blt/docs/274d3dd1df/review/round-02/decision.md`
- `cd /config/workspace/Billet && blt show B268` (Hash `ddfdbabc5305bd2a`)
