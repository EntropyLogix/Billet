# Handoff: B115, round 02

## Summary

Fixed D1 to D4 from round-01 `decision.md`, and changed the start and `use` line to `Chapter: CHAPTER (TEXT)`, as the person decided (contract text after the audit). `move` now puts the notes back when a write fails. With chapters, the layout check reads no file contents of `general`; only the start reads `current.md`; `use` replaces it without reading it. With no chapters, `topic BAD` gives the name error first, as in B113.

## Changes

- `loop/bin/loop`:
  - `nav_layout`: finds chapters first. With chapters, it checks only the type of root `index.md`, `open.md`, `topics`, `about.md`, `current.md` (file or directory, not a link); it reads no contents. With no chapters, it keeps the B113 order (index, open, topics) and checks `general` in full, so old notes give the same errors as before. It never reads `current.md`.
  - `nav_current_format` replaced by `nav_current_name` (mark line, then one line); only `nav_start` calls it. A second line that is not a chapter name, or a chapter that does not exist, gives `current chapter NAME does not exist in DIR.` with `Next: blt-loop navigator use general`; a file without the mark line is still a foreign file.
  - `nav_start`: when another chapter is current, `general` gets the summary check only (`about.md`, `index.md`, stat of `open.md`); its count comes from `index.md`.
  - `nav_chapter`: a new chapter checks `general` with the summary check, not the full check (no read of root `open.md`).
  - `nav_use`: unchanged code; it now reads no `current.md`, because the layout check no longer does.
  - `nav_topic`: new `nav_topic_syntax` checks the `[CHAPTER.]NAME` form before `nav_need_dir` (D4).
  - `nav_index` split into `nav_index_text` (prints) and `nav_index` (writes).
  - `nav_move`: makes all new files first (source and target `open.md`, both indexes) and backups of source `open.md`, source `index.md` and target `open.md`. Order of writes: target `open.md`, topic file, source `open.md`, source `index.md`, target `index.md`. On any failure, `nav_move_undo` puts back each changed file, removes all temporary files, and refuses `cannot move topic FROM.TOPIC; the notes did not change.` If the undo also fails, it refuses and names both chapter directories. New helpers `nav_move_clean`, `nav_move_undo`.
  - `Chapter: %s (%s)` in `nav_use` and `nav_start`.
- `loop/README.md` (`## Navigator`): only the start reads `current.md`; `use` puts in the new name without reading the old one, so `use general` fixes a bad `current.md`; no other command reads it; chapter counts come from each `index.md`; a failed `move` puts the notes back.
- `tests/cli.rs`: `Navigator` helper split into `command`, `run_in`, `run_with_mv` (an `mv` shim first on `PATH`), `output`; new `nav_files`; three new tests; changed `Chapter:` expectations, the `BAD NAME` `current.md` case, and README needles.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: a failed write of `move` changes nothing; start and `show` work after it | `tests/cli.rs:31958` `loop_navigator_move_keeps_the_notes_when_a_write_fails`: an `mv` shim fails, in turn, for target `open.md`, target topic file, source `open.md`, source `index.md`, target `index.md`; each run exits 2 with `cannot move topic general.api; the notes did not change.`, all files and directories under the notes are byte-equal to before (no temporary files), start lists both counts, `show general.api` and `show zed.db` show their threads. Then a move with the shim passing works and leaves no `.tmp.`/`.bak.`/`.append.`/`move.log.` files. Mutant (undo does nothing): test fails at `tests/cli.rs:31996`. |
| D2: start with another chapter current, and a command on another chapter, do not read root `open.md` | `tests/cli.rs:32035` `loop_navigator_reads_only_the_named_chapter`: root `open.md` mode `000`, `zed` current: start exits 0 and lists `- general: project-wide notes (open threads: 1)` (from `index.md`); `show zed.api` and `decide zed.api` exit 0. Mutants (layout reads root `open.md`; start does the full `general` check): test fails at `tests/cli.rs:32054`. |
| D3: only start reads `current.md`; `use` replaces it | `tests/cli.rs:32035`: `current.md` mode `000`: `show zed.api` and `use general` exit 0, `current.md` is `general`. Second line `Zed`: `show zed.api` and `decide zed.api` work, start refuses `current chapter Zed does not exist in DIR.` / `Next: blt-loop navigator use general`, `use general` fixes it, start then works. Mutant (layout reads `current.md`): fails at `tests/cli.rs:32069`. `tests/cli.rs:32199` (`BAD NAME` line gives the same refusal; no mark line is a foreign file). README: needles at `tests/cli.rs:32281` in `loop_navigator_role_text_and_docs`. |
| D4: with no chapters, `topic BAD` gives the name error first | `tests/cli.rs:32107` `loop_navigator_topic_name_error_comes_before_the_notes_check`: no notes directory; `topic BAD`, `topic Zed.api`, `topic zed.BAD` give the name errors; `topic api` gives the missing directory error; no directory is made. Mutant (syntax check after `nav_need_dir`): fails at `tests/cli.rs:32110`. |
| Person's decision: `Chapter: CHAPTER (TEXT)` in start and `use` | `tests/cli.rs:31450` `loop_navigator_chapters_start_chapter_and_use` (`Chapter: general (project-wide notes)`, `Chapter: auth (Authentication and login)` in `use` and start); `tests/cli.rs:32035` (`Chapter: zed (Later work)`). |
| No chapters: B113 errors unchanged | `tests/cli.rs:31235` `loop_navigator_setup_refuses_foreign_notes_files` passes unchanged (it failed with an early version of this fix that read no contents also with no chapters; the B113 order is now kept). |
| Other contract items (unchanged since round 01) | Full suite passes, including the round-01 tests named in round-01 `handoff.md`. |

## Contract notes

None.

## Checks run

- `cargo fmt --check`: exit 0
- `sh -n loop/bin/loop`: exit 0
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: exit 0
- `cargo test --quiet --locked`: exit 0 (13 unit tests, 355 CLI tests)
- Five mutants (above), each run on `loop/bin/loop` with the named test, then the file put back from a copy (`cmp` equal); copy removed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b115
Branch: b115-add-chapters-to-navigator-notes
Fingerprint: HEAD 2eaa02010578a80749787e84dedfa29e2c166ace diff 10997e71ba79 untracked e69de29bb2d1
