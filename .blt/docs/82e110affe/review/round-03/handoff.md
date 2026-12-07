# Handoff: B113, round 03

## Summary

`navigator make` and `navigator place` refuse foreign `index.md` and
`open.md` files before they write anything. Notes made by blt-loop still
work with `place`.

## Changes

- `loop/bin/loop`: check both files in `nav_setup` before any write. Use
  the saved index mark and open threads heading. Refuse other file types
  and links at those paths as well.
- `tests/cli.rs`: check both commands with each foreign file and check
  `place` with notes made by blt-loop.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 02 D1: refuse foreign files | `tests/cli.rs:25339`: both commands exit 2 with the file path and `Next: blt-loop navigator place DIR` for each foreign file. Both files and the loop file stay the same, and no `topics` directory is made. `place` still saves a path with notes made by blt-loop and keeps those notes. `loop/bin/loop:5645` checks both files before writes. |
| Start reads saved notes (round 01 D1) | `tests/cli.rs:25019`: start prints the saved index and T2, not the done T1 or topic text, and leaves the index and Git status unchanged. |
| Start offers setup (round 01 D2) | `tests/cli.rs:25019`, `tests/cli.rs:25314`: start offers `make` or `place` for a missing directory and `make` for an empty one. Start leaves the empty directory alone. |
| Default, project, and personal paths (round 01 D3, D7) | `tests/cli.rs:25019`, `tests/cli.rs:25149`: default is `.navigator`; a personal `~` path wins; a linked checkout uses the main checkout for a project path. A failed `place` leaves the last good path in the loop file. |
| Plain Markdown tools and index (round 01 D4) | `tests/cli.rs:25019`: the topic holds a dated decision with an issue ID. The index counts decisions only under `## Decisions`. `done` keeps T1 with a done date and drops the count from two to one; `show` prints the topic and T2. The tools use no Atlas code (`loop/bin/loop:5503`). |
| Git warning and commits (round 01 D5) | `tests/cli.rs:25149`, `tests/cli.rs:25392`: no warning outside Git; inside Git the last line names only the changed note files. No warning for ignored or committed notes. `loop/roles/navigator.md` says to commit only when asked. |
| Start the role without an issue (round 01 D6) | `tests/cli.rs:12044`: `here` and `session` say to start the navigator here with no issue ID when asked. `off` does not allow the agent to start the role on its own. |
| Notes language | `tests/cli.rs:25279`: start asks until the person sets the language. Start then shows that language and does not ask again for that project. `loop/roles/navigator.md` puts the repo rules before the question. |
| Skill and README | `tests/cli.rs:16076`: usage lists the public role and its tool commands. `loop/README.md:498` describes the role and notes. |
| Role rules from the draft | `loop/roles/navigator.md` keeps the rules on reading a topic, giving advice, and recording and naming results. It uses `--if-hash` because B110 is in the base. No live navigator talk was tested. |

## Contract notes

- 2026-12-06 20:44:15 UTC, first note: done. `loop/roles/navigator.md:41`
  says to read the index first, make a topic when none fits, and say so.
- 2026-12-06 20:44:15 UTC, second note: done. The Navigator part of
  `loop/README.md` says the person can ask for any topic. It, the role,
  and the tool help and messages give no sample topic names.

## Checks run

- `sh -n loop/bin/loop`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed.
- `cargo +1.89 test --quiet --locked`: 13 library and 295 CLI tests
  passed. An earlier run with `TMPDIR` inside the linked worktree failed
  because test projects found the outer checkout. The full run with the
  default temp path passed.
- `git diff --check`: passed. `git status --short` showed only the
  expected issue files.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b113
Branch: b113-add-the-navigator-role-to-blt-loop
Fingerprint: HEAD d97bec0eabdaeea82a34183a5707f2438f367aa4 diff 6300c0172c5c untracked 46433eb46f82
