# Handoff: B159, round 02

## Summary

Fixed D1-D12 from round 01. No contract change. The code is not committed.

## Changes

- Report a write as done once the journal marks it done. Keep the journal if cleanup fails. Keep undo before commit.
- Keep old thread number limits and free text. Allow empty old topics after the first edit. Keep move links when a chapter name changes.
- Use the source topic's state for thread edits. Keep hidden threads out of open views and orphan threads out of topic history.
- Find the same notes without Git for `remove`. Check pause before the `place` target. Match the thread text and command forms to the design.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract 1 | `tests/cli.rs:40868,42293`: close and reopen each kind; closed rows and history hints; hidden notes keep their own state; current chapter goes to `general`. Read views and refused edits keep the same files. |
| Contract 2 | `tests/cli.rs:41168`: summary changes, stable numbers and matching search rows; literal `--replaces` after `--`; after the middle note is removed the chain still blocks reopen under closed parents. |
| Contract 3 | `tests/cli.rs:41311,41401,41434,41656`: all four removal forms, exact rows and one last notice, no note text or Git line. The same topic removal prints the same text before and after a commit. No Git shim calls. Linked, named registry and separate checkout cases keep the other notes, registries and Git indexes. |
| Contract 4 | `tests/cli.rs:38744,41168,41753,42373`: whole-topic move keeps move links; rename keeps the current chapter and relabels links. A moved decision keeps its number. A closed orphan can move in its chapter and reopen. Refuse a taken name, missing note, rename of `general` and thread move across chapters. |
| Contract 5 | `tests/cli.rs:41895`: a second start sees pause. Each blocked form leaves notes and settings unchanged. Reads, all four removes, pause and resume work. |
| Contract 6 | `tests/cli.rs:42203,42243,42334`: remove, rename and reuse of a chapter name keep high numbers in old and new notes. |
| Contract 7 | `tests/cli.rs:42373,42547`: after a path change, a fault or stop before commit restores the old tree, including `.state.json` and `current.md`. A cleanup fault after commit keeps the removed state. The next run clears the journal. |
| Contract 8 | `tests/cli.rs:42019`: old empty topic, stale index, done and moved threads, and free lines. Reads change no bytes. The first edit keeps the same decision numbers, dates and text. |
| Contract 9 | `tests/cli.rs:19746,39442`: help, usage and guide show the full forms; the role gives a result with `close thread`. Prompt snapshots check the role text. |
| Contract 10 | See Checks run. |
| D1 | `tests/cli.rs:42373`: when `db.md` is absent, a fault stops the `current.md` write. The command exits 2 with no success output and the whole tree restored. After the prune fault the command exits 0 with the removal rows and a `.done` journal; the next start clears it. |
| D2 | `tests/cli.rs:42203,42243`: old `T9` is not reused after thread, topic or chapter removal. Rename keeps both limits; an old `T12` at the new name takes priority. |
| D3 | `tests/cli.rs:42019`: `show empty` works after `pause` and after a decision edit in another topic. |
| D4 | `tests/cli.rs:42019`: the old probe line and a line that looks like a valid decision stay free text after edits. `find` does not count either as a decision. |
| D5 | `tests/cli.rs:41114,42293`: close, reopen and move refuse under a closed source, with the chapter first. A hidden open thread is absent from start and the index. |
| D6 | `tests/cli.rs:41434,41656`: `show` and Git-free `remove` use the same notes with a newline in the linked main path, in a submodule and with a separate Git directory. Raw Unix path bytes work for removal. A missing main checkout refuses. |
| D7 | `tests/cli.rs:42373`: move, remove and rename twice. A fault or stop before commit restores all old bytes. On success the old history differs only in the names. |
| D8 | `tests/cli.rs:41853`: the orphan stays in chapter history and `find`, not the new topic's history, until a move attaches it. |
| D9 | `tests/cli.rs:41950`: a `place` target with a line break gives the resume hint before the path check. |
| D10 | `tests/cli.rs:40868,41825`: separate close and done text, blank and multiline result and summary refusals, quoted result in the moved-ID hint and refusal of a bare destination. Refusals leave files unchanged. |
| D11 | `tests/cli.rs:19746,39442`: full forms, allowed commands during a pause and the one-step edit rule. |
| D12 | The tests above cover lead-12. In separate probe copies, mutant A failed `loop_navigator_close_and_reopen_each_kind` because it closed the child decision. Mutant P failed `loop_navigator_replaces_chains_and_find` because it took the literal `--replaces` as an option. Both copies were removed. |

## Contract notes

None listed for this round.

## Checks run

- `cargo fmt --all` and `cargo fmt --all -- --check`: exit 0.
- `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet`: exit 0, 583 passed, 1 ignored.
- Linux only. Windows and case-insensitive file systems were not checked.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff 361d727d9b76 untracked 26c78e1e646c
