# Handoff: B113, round 02

## Summary

The navigator starts without writing notes. It reads the saved index and
open threads. Setup, path changes, decision counts and Git warnings
follow the round 01 decision. The role makes topics as the talk needs
them.

## Changes

- `loop/bin/loop`: check the notes layout at start; set up notes before
  saving a new path; count decisions by section; limit the Git warning
  to notes and print it last.
- `loop/roles/navigator.md` and `loop/README.md`: explain setup and how
  topics come from the talk.
- `loop/roles/invoke.md`: start the navigator here with no issue ID when
  the person asks and invoke is on.
- `tests/cli.rs`: check start, setup, failed moves, decision counts,
  Git warnings, invoke rules and the main checkout path.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: read the saved index and open threads | `tests/cli.rs:25125`: save and commit an index that differs from the topics. Start prints it as saved, prints T2 but not the done thread T1 or the topic text, and leaves the index and Git status unchanged. `loop/bin/loop:5783`: start does not call the index writer. |
| D2: offer setup for an empty directory | `tests/cli.rs:25314`: start says `is not set up`, offers `navigator make`, and leaves the directory empty. After `make`, `topic api` adds the topic. `loop/roles/navigator.md:15`: ask before setup. |
| D3: keep the last good path | `tests/cli.rs:25209`: refuse use of the loop file path without creating it. After a good `place`, a regular file as the target gives exit 2 and no success text, leaves the loop file bytes unchanged, and start still uses the good path. |
| D4: count decisions only in `## Decisions` | `tests/cli.rs:25092`: add a dated line in `## References`. After the index is made again, it still counts one decision. |
| D5: name only note files in the last line | `tests/cli.rs:25339`: with `.`, the last line lists the three note files, not other changes. No warning for committed or ignored notes. An `index.md` directory does not put its files in the warning. `tests/cli.rs:25149`: no warning outside Git. |
| D6: start without an issue ID | `tests/cli.rs:12044`: both `here` and `session` say to run `blt-loop navigator` here and not ask for an ID. `off` still says not to start the role. |
| D7: use the main checkout for a relative path | `tests/cli.rs:25149`: the linked checkout finds `nav-notes` in the main checkout, not in the linked one. `../notes` still works outside Git. |
| Default, project and personal paths | `tests/cli.rs:25019`: default is `.navigator`; start offers `make` or `place` when it is missing. `tests/cli.rs:25149`: project path works, a personal `~` path wins, and the project path still works when the loop file is not valid. |
| Plain Markdown tools and index | `tests/cli.rs:25019`: `topic`, `decide`, `open`, `done` and `show` write or print the right data. The index shows one decision and two open threads. The done thread stays in `open.md` with a date and the count drops to one. `loop/bin/loop:5503` uses no Atlas code. |
| Notes language | `tests/cli.rs:25279`: start asks until the language is set in the person's loop file. It does not ask again for that project. `loop/roles/navigator.md:13` puts the repo rules before the question. |
| Skill usage and README | `tests/cli.rs:16076`: skill forms match the public usage, with `navigator` and the note commands in their right lists. `loop/README.md:498` describes the role and notes. |
| Role rules from the draft | Read `loop/roles/navigator.md` against `navigator-role.md`: it says when to read a topic, how to give advice, how to record results and say so in one line, and when to commit. B110 is in the base, so the issue update uses `--if-hash`. No live navigator talk was tested. |

## Contract notes

- 2026-12-06 20:44:15 UTC, first note: done. `loop/roles/navigator.md:41`
  says to read the index first, make a topic when none fits, and say so.
  `tests/cli.rs:25019` checks that the tool refuses bad names.
- 2026-12-06 20:44:15 UTC, second note: done. Read the role, the Navigator
  part of `loop/README.md`, and the navigator usage and messages in
  `loop/bin/loop`: no sample topic names. The README says the person can
  ask for any topic.

## Checks run

- `sh -n loop/bin/loop`: passed.
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --quiet --locked --all-targets -- -D warnings`: passed.
- `cargo test --quiet --locked`: 13 library and 294 CLI tests passed.
- `cargo +1.89 test --quiet --locked`: passed before the last edge case fixes.
  `cargo +1.89 test --quiet --locked --test cli loop_navigator`: all five
  navigator tests passed after those fixes.
- `git diff --check`: passed. Git path probes used fresh temp dirs.
  `git status` after the probes showed no new worktree files.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b113
Branch: b113-add-the-navigator-role-to-blt-loop
Fingerprint: HEAD d97bec0eabdaeea82a34183a5707f2438f367aa4 diff 200e221f24a9 untracked 46433eb46f82
