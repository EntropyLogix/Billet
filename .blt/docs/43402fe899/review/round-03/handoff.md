# Handoff: B115, round 03

## Summary

Fixed D1 to D3 from round-02 `decision.md`, and the contract point added after round 02 (an index rebuild that cannot read a topic file or `open.md` refuses and keeps the old `index.md`, also in the B113 commands). Index text is now made in the shell, and a read error stops it. `topic`, `decide`, `open`, `done` and `move` first make the index text of each chapter they change, and refuse before any write if a read fails. A failed undo of `move` keeps the backups it could not put back, and names them.

- With mode `000` on a topic file, the B113 layout check (`nav_check_topic`, `sed`) refuses first with `the file … was not made by blt-loop.`, as before this change; I did not change that message. The `awk` and `grep` shims reach the new index check.
- If a read fails only in the rebuild after the write (the file became unreadable between the check and the rebuild), `nav_index` refuses and keeps the old `index.md`, but the topic or `open.md` write stays. Not covered by a test.

## Changes

- `loop/bin/loop`:
  - `nav_index_text` replaced by `nav_index_make` (`loop/bin/loop:9587`): it puts the index text in `NAV_INDEX`; when `awk` on a topic file fails, or `grep -c` on `open.md` exits 2 or more, it sets `NAV_BAD` and returns 1. Its variables have a `nav_i` prefix, so they do not change `file` and others in the callers.
  - `nav_index` (`:9577`): refuses `cannot read FILE; DIR/index.md did not change.` and writes nothing when `nav_index_make` fails.
  - New `nav_index_check` (`:9583`): refuses `cannot read FILE; the notes did not change.`. Called before the first write in `nav_topic` (`:9752`), `nav_decide` (`:9773`), `nav_open` (`:9813`), `nav_done` (`:9896`), and for both chapters in `nav_move` (`:9952-9953`).
  - `nav_move`: both indexes are made with `nav_index_make`; a failure calls `nav_move_undo` (D1).
  - `nav_move_undo` (`:10024`) and new `nav_move_keep` (`:10051`): a backup that `mv` cannot put back is not removed; the refusal gets a second line `Kept backups: PATH, ...` (D2).
- `loop/README.md` (`## Navigator`): the prefix sentence names `topic`, `decide`, `open`, `done`, `show` and the forms of `move`; start, `use`, `chapter`, `make`, `place` take no prefix (D3). The `move` paragraph also covers an index that cannot be made and kept backups. A new paragraph says that the commands that make `index.md` again refuse and change nothing when they cannot read a file.
- `tests/cli.rs`: `Navigator::run_with_shim` (any env values; `run_with_mv` uses it), `nav_shim` (writes a shim that runs the real tool unless its case fails), three new tests, new README needles.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: `move` changes nothing and refuses when an index cannot be made | `tests/cli.rs:32057` `loop_navigator_move_refuses_when_an_index_cannot_be_made`: an `awk` shim exits 2 for `chapters/zed/topics/api.md` (read only after the topic moved): exit 2, `cannot move topic general.api; the notes did not change.`, all files and directories byte-equal to before (no temporary files), start lists both counts, `show general.api` and `show zed.db` show their threads. Second case, shim on `chapters/zed/topics/db.md`: refused before any write with `cannot read …/chapters/zed/topics/db.md; the notes did not change.`, same checks. Mutants killed: `awk` error ignored in `nav_index_make`; no precheck in `nav_move`. |
| D2: a failed undo keeps and names the backups | `tests/cli.rs:32114` `loop_navigator_move_keeps_the_backups_when_the_undo_fails`: `mv` shim fails for target `chapters/zed/index.md`, and for `chapters/zed/open.md` when the source is a `.bak.` file. Exit 2; stderr is `cannot move topic general.api, and cannot undo the change in NOTES and NOTES/chapters/zed.` then `Kept backups: NOTES/chapters/zed/open.md.bak.XXXXXX`; exactly one `.bak.` file is left, and its bytes equal `chapters/zed/open.md` before the move; `api.md` is back in `general`. Mutant killed: the backup path not cleared after a failed restore (so it is removed). |
| D3: README names the commands that need the prefix | `tests/cli.rs:32511` and the needles before it in `loop_navigator_role_text_and_docs`; the test passes. |
| Contract: every index rebuild (`topic`, `decide`, `open`, `done`, `move`) refuses and keeps the old `index.md` when it cannot read a topic file or `open.md` | `tests/cli.rs:32177` `loop_navigator_index_refuses_when_a_file_cannot_be_read`: (1) `topics/db.md` mode `000`; each of `decide general.api`, `open general.api`, `done general.T1`, `topic general.new`, `move general.api zed` exits 2, `index.md` byte-equal, all notes byte-equal. (2) `awk` shim on `topics/db.md`: same five commands give `cannot read …/topics/db.md; the notes did not change.`, files byte-equal. (3) `grep -c` shim on `open.md`: same five commands give `cannot read …/open.md; the notes did not change.`, files byte-equal. Then `decide` works and the index has `- api: decisions 2, open threads 1`. Mutants killed: `awk` error ignored; both `open.md` read checks removed; no precheck in `nav_decide`. |
| Other contract items (unchanged since round 02) | Full suite passes, including the tests named in the round-01 and round-02 handoffs. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`: exit 0
- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: exit 0
- `cargo test --quiet --locked`: exit 0 (13 unit tests, 358 CLI tests)
- Seven mutants (above), each on `loop/bin/loop` with the named test, then the file put back from a copy (`cmp` equal); copies removed. One more mutant (only the per-topic `grep -c` check removed) survived: the total `grep -c` on the same `open.md` then refuses with the same text, so that check is a second guard, not a gap.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b115
Branch: b115-add-chapters-to-navigator-notes
Fingerprint: HEAD 10beaa0c7cc2ccc02d249145d860144674104808 diff ce5595b72f30 untracked e69de29bb2d1
