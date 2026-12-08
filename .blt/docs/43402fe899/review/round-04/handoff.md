# Handoff: B115, round 04

## Summary

Fixes D1 to D3 of round 03. `open` and `move` refuse when they cannot read the thread numbers. `topic` removes the new topic file when the index cannot be made, and prints `added` only after the index is written. New tests catch the loss of each read check of the index. As the person decided, `decide`, `open` and `done` keep their write when only the read after the write fails (no D4).

## Changes

- `loop/bin/loop:9779` `nav_next_thread`: reads the thread numbers with `sed`; when `sed` fails, refuses with `cannot read FILE; the notes did not change.` Used by `nav_open` (`:9837`) and `nav_move` (`:9975`), before any write.
- `loop/bin/loop` `nav_topic` (`:9755-9771`): a new topic file is written, then the index is made. When it cannot be made, `nav_topic_drop` (`:9774`) removes the new file and the command refuses; when the index write fails, it also removes the new file. `Topic … added` comes after the index write. For an existing topic, the index is made before `Topic … exists`.
- `loop/README.md:628-634`: the sentence on read errors now says what happens when a read fails only after the write (`topic` removes the new file, `move` puts the notes back, `decide`, `open` and `done` keep their write; the old `index.md` stays; the next write makes it again).
- `tests/cli.rs`: three new tests and the helper `nav_thread_ids_unique`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:32275` `loop_navigator_refuses_when_the_thread_numbers_cannot_be_read`: a `sed` shim fails on `chapters/zed/open.md` for `move general.api zed` and on `open.md` for `open general.api`; asserts exit 2, empty stdout, `cannot read FILE; the notes did not change.`, `nav_files` byte-equal, no ID twice in either `open.md`; after, without the shim, `open` gives `general.T2` and `move` gives `zed.T2`, `zed.T3`. |
| D2 | `tests/cli.rs:32335` `loop_navigator_topic_removes_the_new_file_when_the_index_cannot_be_made`: an `awk` shim fails on `*/topics/new.md` (read only after the write); asserts exit 2, empty stdout (no `added`), the refusal line, no `topics/new.md`, `index.md` and all notes byte-equal; then start and `show general.api` exit 0, and `topic general.new` works. |
| D3 | `tests/cli.rs:32380` `loop_navigator_index_checks_each_read`: a `grep` shim that fails only the per-topic `grep -c` pattern (`decide general.api`), only the total pattern (`decide general.api`, and `topic zed.new` in chapter `zed` with no topics); an `awk` shim that fails the second read of `topics/db.md`, that is the read in `nav_index` after the write, for `decide`, `open` and `done`. Each asserts exit 2 and the old `index.md` bytes. |
| D3 mutation check | Command: in the worktree, each check removed in turn (sed status in `open`, in `move`, the drop in `topic`, per-topic `grep -c` status, total `grep -c` status, `|| refuse` in `nav_index`), then `cargo test -q --test cli loop_navigator`. Result: each run fails exactly one test (the matching new test, 20 passed, 1 failed); script restored, `cmp` equal. |
| README sentence | `loop/README.md:628-634`, read in the diff. |
| Person's decision (no D4) | No change to `decide`, `open`, `done` after their write; the round 03 rejected point stands. |

## Contract notes

## Checks run

- `cargo fmt --check`: ok.
- `cargo clippy -q --all-targets -- -D warnings`: no output.
- `cargo test -q`: all passed (13, 361 and the empty targets).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b115
Branch: b115-add-chapters-to-navigator-notes
Fingerprint: HEAD 10beaa0c7cc2ccc02d249145d860144674104808 diff f6072556e29d untracked e69de29bb2d1
Change: 65c3aaf5b8722750c5ba00df4451baea3760b3ea
