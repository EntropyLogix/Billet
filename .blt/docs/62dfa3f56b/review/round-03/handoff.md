# Handoff: B159, round 03

## Summary

Fixed D1-D5 from round 02. No contract change. The code is not committed.

## Changes

- Refuse removal in a linked tree with no main checkout. Do not call Git or use the linked copy. Keep `BLT_DIR` as an override.
- Read the last 1.5.x close or move tag. Keep an old thread out of a new topic with the same name until an explicit move.
- Keep the action, kind and arguments in prefix hints. Give a topic in the new thread's chapter in moved-ID hints.
- Refuse Unicode line breaks in topic summaries on create and update.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Contract 1 | `tests/cli.rs:40915,42515`: close and reopen each kind. Closed views give history hints. Closing the current chapter selects `general`. Hidden notes keep their own state. Read views and refused edits keep the files. |
| Contract 2 | `tests/cli.rs:41215`: the index shows summary edits, and read views keep stable numbers. Search gives only matches. The literal `--replaces` works after `--`. Removing a middle decision does not break the chain or let a second decision reopen. |
| Contract 3 | `tests/cli.rs:41376,41466,41499,41721,41818`: all four removes, exact rows and one final notice, no note text or Git footer. The output is the same with or without a commit. The Git shim records no call. Linked, bare, named registry and separate checkout cases protect the other notes, registries and Git indexes. |
| Contract 4 | `tests/cli.rs:38791,41895,42595`: whole-topic move keeps its links, and rename keeps the current chapter and note data. A moved decision keeps its number. An old done thread can move within its chapter and reopen. Name and target refusals keep the files. |
| Contract 5 | `tests/cli.rs:42045`: a second start sees the pause. Reads, all remove forms, `pause` and `resume` work. Blocked commands give the resume hint before target checks and leave notes and settings unchanged. |
| Contract 6 | `tests/cli.rs:42425,42465,42556`: old and new numbers are not reused after removal, rename or reuse of a chapter name. |
| Contract 7 | `tests/cli.rs:42595,42769`: a failure or stop after a path changes restores the whole tree, including `.state.json` and `current.md`, with no success output before commit. Recovery keeps a removal that did commit and clears its journal. |
| Contract 8 | `tests/cli.rs:42169,42335`: a stale index, empty topic, done and moved rows, and free text from 1.5.x. Reads do not write. Edits preserve numbers, dates, text and move links. |
| Contract 9 | `tests/cli.rs:19739,39489` and navigator prompt snapshots: command forms, pause rules, results and the one-step edit rule. |
| Contract 10 | See Checks run. |
| D1 | `tests/cli.rs:41818`: `show` and `remove` give the same refusal when the bare directory is named `.git`, both with `core.bare` in the common config and with the flag in the linked tree's config. The failing Git shim records no call. No success output or change to either set of notes, registry or index. |
| D2 | `tests/cli.rs:42169`: exact history for `Keep (done later)` followed by a real move tag and for the reverse case. The rows keep both dates and the link. Reads change no bytes, the first edit leaves the same history, and the new thread file keeps the same data. |
| D3 | `tests/cli.rs:42335`: a new `api` does not take an old 1.5.x thread. Chapter history and `find` still show it. Topic history does not. Reopen refuses without a write. An explicit move attaches the thread and then reopen works. |
| D4 | `tests/cli.rs:38608,38791,41895`: prefix hints keep kind, result, number and flags. A moved-ID hint uses `later` for both the ID and topic and keeps a named topic in that chapter. Refusals leave notes unchanged. |
| D5 | `tests/cli.rs:41215`: create and update refuse U+2028, U+0085 and U+2029. The notes tree stays the same. Normal summaries still show in the index. |

## Contract notes

None listed for this round.

## Checks run

- `cargo fmt --all`, `cargo fmt --all -- --check` and `git diff --check`: exit 0.
- `cargo clippy --offline --locked --quiet --all-targets -- -D warnings`: exit 0.
- `cargo test --offline --locked --quiet`: exit 0, 585 passed, 1 ignored.
- `cargo +1.89 test --offline --locked --quiet`: exit 0, 585 passed, 1 ignored.
- Linux only. Windows and case-insensitive file systems were not checked. Without `BLT_DIR`, removal refuses when it cannot tell from the local Git config that a linked tree has a main checkout.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b159
Branch: b159-open-close-and-remove-navigator-notes
Fingerprint: HEAD ca248cf8ca0a6019b5754e08d66aa1587e8d72da diff d6ec047e6d2f untracked 76b90a93bc44
