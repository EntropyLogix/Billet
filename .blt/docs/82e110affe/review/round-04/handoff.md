# Handoff: B113, round 04

## Summary

The navigator has no notes language setting. It checks the notes before it
writes, and it saves each new decision or thread on its own line.

## Changes

- Use count labels that work for every number.
- Mark navigator files with a format version. Check the index, open
  threads, and topic names and headers before use. Start shows only the
  saved index and open threads. Setup does not take over unmarked notes
  from earlier rounds.
- Remove the language command and setting. Put the one-line notes rules
  in the role.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: No notes language setting | `tests/cli.rs:25348` checks no language line or question at start, an unknown command for `navigator language Polish`, and a refused `language` key in the loop file. `grep -qi language loop/roles/navigator.md` found no match. `loop/roles/navigator.md:47` gives the Basic English and one-line rules, including what a new decision replaces. |
| D2: Count labels | `tests/cli.rs:25018` checks `decisions 1` and open thread counts 1 and 2. `tests/cli.rs:25162` checks `decisions 2`. |
| D3: Do not take over other files | `tests/cli.rs:25406` checks both setup commands against a reused title and an old index mark. Start and all note writes refuse foreign notes, including a topic at a known path. Refusals name the file and give `Next: blt-loop navigator place DIR`. The test checks unchanged files and loop file, including a path with `missing/..`, and checks that `place` keeps notes made by `make`. |
| D4: One item per line | `tests/cli.rs:25162` removes the final newline from `open.md` and a topic file. The next `open` and `decide` give two separate records each. The index counts two open threads, and `done T2` succeeds and lowers the count to one. |
| Default, project, and personal paths | `tests/cli.rs:25018`, `25217`, and `25381` check the default, a relative project path from the main checkout, a personal `~` path that wins, and setup of a missing or empty directory. A failed `place` keeps the last good path. |
| Plain Markdown, index and done history | `tests/cli.rs:25018` checks a dated decision with an issue link, a dated done record kept in `open.md`, and `show` for one topic. It checks that start prints the saved index and only open threads, not topic text, and does not write. `loop/bin/loop:5705` builds the Markdown index without Atlas. |
| Git warning and commits | `tests/cli.rs:25217` and `25585` check no warning outside Git or for clean or ignored notes. In Git the warning is last and names only changed notes. `loop/roles/navigator.md:55` says to commit only when asked. |
| Role and usage | `tests/cli.rs:12044` checks how the role starts with no issue ID. `tests/cli.rs:16076` checks public and internal usage. `loop/SKILL.md:3` lists `navigator`; `loop/README.md:498` explains the role. I read `loop/roles/navigator.md` against the draft. It uses `--if-hash`, which `git show HEAD:src/commands.rs` confirms is in the base. Live talk was not tested. |

## Contract notes

- 2026-12-06 20:44:15 UTC, first note: done. `loop/roles/navigator.md:37`
  says to read the index first, make a topic when none fits, and say so.
- 2026-12-06 20:44:15 UTC, second note: done. `loop/README.md:498` says the
  person can ask for any topic. The role, README, help, and tool messages
  give no sample topic names.
- 2026-12-07 05:25:10 UTC: done. The D1 evidence shows no setting, command,
  or question. The role gives the rules for short notes and says to name
  the decision a new one replaces.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check`: passed.
- `cargo +1.89 fmt --all -- --check`: passed.
- `cargo +1.89 clippy --quiet --locked --all-targets --offline -- -D warnings`:
  passed.
- `cargo +1.89 test --quiet --locked --offline`: 13 library and 296 CLI
  tests passed. The test fixtures use the system temp path. An attempt to
  put them in the worktree failed because `blt` found the outer checkout.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b113
Branch: b113-add-the-navigator-role-to-blt-loop
Fingerprint: HEAD d97bec0eabdaeea82a34183a5707f2438f367aa4 diff 9df5f7fe2b6e untracked fa8df794a828
Change: 66553627738d59d52985db4484a70bf4ebafa256
