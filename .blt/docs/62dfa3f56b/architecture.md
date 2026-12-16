# Architecture: B159

## Goal

Show notes in force first. Keep old notes easy to find and make each edit
safe to undo if a write fails.

## Decisions

- Keep note text and history in Markdown. Keep only data the tool needs,
  such as number limits, links and the pause time, in versioned metadata.
  Do not keep a second copy of note text in metadata.
- `remove` needs no Git program and runs no Git command, not even for
  project lookup or a `Not committed:` line. List each removed note without
  its text, then print this line once on success:
  `If these notes are kept in Git or another tool, older copies may still have this text.`
  Do not check commits or say that an older copy does or does not exist.
- Use [design.md](design.md) for the commands and views. The `remove`
  decision here and in the issue takes the place of the Git check, per-note
  Git text, Git refusal, and `Not committed:` line for `remove` in that
  design. Other commands keep their Git notices.

## Approach

- Load notes into one model of chapters, topics, decisions and threads.
  Keep a note's own state apart from the state it gets from a parent.
  Use the same rules for the counts, open views, history and search. Do
  not infer note state or links from words in free text. Keep `open.md` for
  open threads once a chapter's thread files use the new format. Keep
  closed threads, including old move rows, in that chapter's history.
  Make indexes from this model, not from text in other views.
- Give each old decision a number in a fixed order: `general` first,
  then chapter name, topic name and row order. Count the old decision
  rows, not the old index totals: the 1.5.0 `nav_decide` in `loop/bin/loop`
  wrote the topic before the index. Reads give numbers without a write.
  Save the number map before a successful edit can change that order or
  remove a row. Keep the same number after an edit. A legacy number scan
  can read decision rows in other chapters; it need not read their thread
  files. Keep normal start and scoped reads local once the map is saved.
  Preserve other text in legacy topics. Read old `done` and `moved to`
  suffixes on checked rows; do not treat those same words in open rows as
  state.
- Keep a decision's chain independent of the live replacement links. A
  removed link in the middle must not split the chain. Keep only IDs and
  limits needed after removal, never the removed text, summary or result.
  Keep a permanent high number for decisions and for thread numbers used
  under each chapter name. On rename carry the chapter's high number to
  the new name, taking the higher limit if that name was used before.
  Keep the old name's limit too. Take the highest row, including closed
  rows, as the starting limit for old thread files.
- A whole-topic move carries the topic and its decisions. Keep its old
  open-thread move behavior: a new ID in the target and a closed link
  row in the source. Keep old done threads in the source too. Leave
  threads whose topics moved away in chapter history until they are
  given a new topic or removed. Do not attach them to an unrelated new
  topic with the same name. Rename updates names in tool links and
  markers, not in free text.
- Reuse the notes lock and `Batch` journal in `navigate/batch.rs`. Validate
  targets and build the new state, affected indexes and any `current.md`
  change before applying a batch. For removal, stage only known notes
  paths for deletion; never sweep up a foreign file or follow a link.
  Keep bytes needed for undo until the batch commits. Recover a stopped
  batch before reading notes. A write that fails before commit restores
  the old files; a stop after commit leaves the new files and recovery
  clears the old copies. Keep support for journals from the old format.
- Store the pause with the notes, not in a session or a process. Check it
  under the notes lock before looking up a blocked command's target.
  `place` must check the active path before looking at its target, even
  though its write uses the destination lock. Keep the source check and
  path change safe from a concurrent `pause`; reuse a held lock for the
  same directory and do not wait for two notes locks in opposite orders.
- `navigate` now calls `issue::working_dir_and_tools` and `issue::locate`;
  both paths use or require Git. Give `remove` a lookup that does not run
  it. Use the same registry and notes path order, including `BLT_DIR`.
  In an ordinary linked worktree, read its on-disk link to find the main
  checkout. Never fall back to deleting notes in the branch's own copy
  when the main path cannot be found. Keep this change in the navigator's
  lookup path; do not change project lookup for other roles.

## Affected code

- `src/loop/navigate.rs`: current layout checks, parsers, `Nav::start`,
  `Nav::use_chapter`, `Nav::git` and the command entry point. Use one view
  for `use` and read-only chapter `show` after checking the command's rules.
- `src/loop/navigate/batch.rs`: `Scope`, `Batch`, journal checks and
  recovery. Add a safe way to undo rename and remove with the same batch
  as note and index writes.
- `src/loop/issue.rs` and `src/store.rs`: current project lookup, linked
  checkout rules and `BLT_DIR` checks. Share path checks where useful.
  `src/clock.rs` has the UTC date and time forms.
- `src/loop/text.rs`, `loop/roles/navigator.md` and `loop/README.md`:
  keep help, role rules and the notes format in step with the commands.
- `tests/cli.rs` has navigator, lock and recovery tests.
  `tests/cli/loop_navigator_fault.c` can force a late write to fail.
  Update navigator prompt snapshots under `tests/snapshots/loop/navigate/`
  for the changed role text and views.

## Steps

1. Add the note model, legacy reader, number rules and shared views.
   Prove old notes can be read without edits, including a stale old index.
2. Wire the command forms, close and reopen, summaries, replace, move
   and rename. Keep the old forms and the whole-topic thread links.
3. Add journaled deletion, Git-free `remove` and persistent pause. Test
   errors late in a batch, recovery and more than one session.
4. Update role text, usage, help and the navigator guide. Run the README
   gates in the B159 worktree.

## Risks and open questions

- The 1.5.x files can lack the final newline, have notes outside the first
  decision section, or have a checked thread for a topic that moved away.
  Do not lose text or reopen those threads on upgrade.
- A late write failure can leave a topic name, number limit or index out
  of step if it is not in the batch. Test a failure after a path changes
  and compare the whole notes tree, including metadata and `current.md`.
- A Git error in the old lookup or footer must not affect `remove`.
  Test outside Git, with a Git shim that records any call, and from a
  linked worktree; check that only the intended notes change.
