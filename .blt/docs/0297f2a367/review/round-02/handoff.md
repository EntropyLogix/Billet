# Handoff: B301, round 02

## Summary

D7 and D8 are fixed; D1 to D6 stay as in round 01 (their tests pass). An old
registration with no `root` file now keeps its session: the project path
comes from the `cwd` lines of the session transcript, and when no path is
found the session is still not added. Adding a session is now all or
nothing: when `root` or `sessions` cannot be written, no registration file
changes, and `navigate` / `navigate load` say in one first line why the
session is not added and go on without it.

## Changes

- `src/loop/navigate/load.rs`
  - `Owner` has a new case `Unknown(DIR)`. `owner()` (`load.rs:167`): for a
    foreign state dir that has the key in `sessions` or `started` but no
    readable `root`, `project_by_transcript()` (`load.rs:146`) reads the
    `cwd` lines of the transcripts of this session (the current one and the
    row path in that dir). It takes the first ancestor with `.blt` whose
    `state_dir()` is that dir. Found: `Other(PATH)`. Not found:
    `Unknown(DIR)`. `Other` wins over `Unknown`; no match at all is `Free`.
    A `root` file that names a gone dir is still free, as in round 01.
  - `Owner::line()` gives the one line for `Other` (as in round 01) and for
    `Unknown`: `This session is the navigator of another project (its files
    are in DIR) and is not added here.`
  - `register()` (`load.rs:241`): reads the old `root` first (a read error
    other than "not found" stops with no change), writes `root` only when it
    is new, then `sessions`. When `sessions` fails, the old `root` is put back
    or the new one removed. Errors name the file (`cannot write PATH: ...`).
  - `register_failed()` (`load.rs:227`): when the session was not yet here,
    the line is `This session is not added here: cannot write PATH: ERROR`;
    when it was here already, `Talk may be old: ...` as before.
  - `register_start()` returns that line; `load()` computes the owner once and
    passes it to `read_talk()`.
- `src/loop/navigate.rs` (`start()`, `navigate.rs:2329`): prints the line from
  `register_start()` first. With a line (other project, unknown project or
  failed registration) it skips `mark_notes_seen` and `mark_start`, so no
  `started` file is written for a session that was not added.
- `src/loop/navigate/transcripts.rs:184`: `transcript_dirs()` moved here from
  `hook.rs` and also reads `payload.cwd` (Codex records). The hook uses it.
- `loop/README.md`: the navigator section names the `started` file, the
  `cwd` lookup for old registrations, the `Unknown` line and the all or
  nothing rule with its line.
- Tests: `tests/cli.rs` two new tests, `src/loop/navigate/load.rs` two new
  unit tests (below).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 `--list` registers nothing | `tests/cli.rs:60035` `loop_navigator_session_stays_the_navigator_of_its_first_project` passes (list output and `kept_talk` byte for byte) |
| D2 one project per session, worktree, gone project | same test, passes |
| D3 read line first and last | `tests/cli.rs:60293` `loop_navigator_load_puts_the_read_line_first_and_last_in_a_long_output` passes |
| D4 long output line | same test, passes |
| D5 hook `--days 1` at 60 KB, `--days 2` at 59 KB | `tests/cli.rs:60382` `loop_hook_compact_asks_for_one_day_when_the_newest_day_is_large` passes (the hook now calls `transcripts::transcript_dirs`) |
| D6 `[image]` parts | `tests/cli.rs:60422` `loop_navigator_load_shows_an_image_of_the_person` passes |
| D7 old registration without `root`, found by transcript `cwd` | `tests/cli.rs:60170` `loop_navigator_old_registration_without_root_keeps_its_project`: after `root` of Proj is removed, `navigate` and `navigate load` in other-proj start with the Proj line; load file has no Proj words; `kept_talk(other_dir)` (`sessions`, `started`, `root`, `talks/*`) byte for byte |
| D7 `started` only (no `sessions`, no `root`) | same test: `sessions` of Proj removed, `started` kept; `load --list` and `navigate` start with the Proj line; files of other-proj byte for byte |
| D7 old registration with no path found | same test, session `s3` (transcript with no `cwd`): `navigate` and `load` start with the `Unknown` line; files of other-proj byte for byte |
| D7 fails without the fix | `owner()` mutated to `continue` on a missing `root` (round-01 code): `cargo test -q --test cli -- loop_navigator_old_registration` → `panicked at tests/cli.rs:60198:5`, output starts `Role:  navigator` (session added) |
| D8 `root` write fails: no change, load goes on | `tests/cli.rs:60240` `loop_navigator_registration_changes_nothing_when_a_write_fails`: `root` is a directory; `navigate load` for new `s2` starts with `This session is not added here: cannot write .../root: `, still prints `Loaded now` and the `Read` line, load file has only the talk of `s1`; `kept_talk(dir)` byte for byte; no day file for `s2`; `navigate` the same and writes no `started` |
| D8 `sessions` write fails after `root`: root put back | `src/loop/navigate/load.rs:564` `register_removes_a_new_root_when_sessions_cannot_be_written` (no `root`, no `sessions` after) and `load.rs:579` `register_puts_back_the_old_root_when_sessions_cannot_be_written` (old bytes back) |
| D8 fails without the fix | round-01 `register()` put back: `cargo test -q --test cli -- loop_navigator_registration_changes` → `panicked at tests/cli.rs:60264:5` (`Loaded now: 2026-12-16 (1 KB), 2026-12-15 (1 KB)`, so `s2` was added); rollback block removed: `cargo test -q -- load::tests::register` → both unit tests panic (`load.rs:567` root exists; `load.rs:577` root has the new path) |
| README, help, role text agree | `loop/README.md` navigator section updated; help (`src/loop/help.rs:391`) already says a session of another project is not added; full suite passes (`loop_navigator_role_text_and_docs`) |

## Contract notes

No `Contract notes:` in the header. The navigator notes of 2026-12-24
11:42:49 are followed: D7 uses the `cwd` lines of the transcript, as the
hook does, and the state hash of each found root; D8 never refuses `load`
because of a failed registration, it reads the talk that is there and says
in one line why the session was not added.

## Checks run

- `cargo fmt --check`: no output, exit 0.
- `cargo clippy -q --locked --all-targets -- -D warnings`: no output.
- `cargo clippy -q --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: no output.
- `cargo test -q --locked --no-fail-fast`: exit 0; cli 1079 passed, 1
  ignored; bin 185 passed; others 14, 23 passed.

## Disputed

- D8 "Done when ... a later project cannot register that session": after a
  failed registration no file names the session, so by contract point 2 it is
  the navigator of no project yet, and its talk is in no day file of the first
  project. The test shows the opposite case on purpose: a later project adds
  it (`assert_ne!(navigator_dir_of(&n, "claude:s2"), dir)`). This is what
  lead-2 asks ("leave the session available to register only after the state
  can be written completely"). A partial row with no `root`, the case that
  let a later project take the session, now cannot be made by `register()`,
  and if it is there (old version) D7 keeps it in its project.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b301
Branch: b301-keep-talks-apart-and-show-the-read-line-first-in-navigate-load
Fingerprint: HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff 9400cbb8b260 untracked e69de29bb2d1
