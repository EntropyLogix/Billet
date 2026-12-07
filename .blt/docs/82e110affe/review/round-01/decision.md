# Decision: B113, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Read the saved index at start

- Change: accept `lead-1`. Start reads the saved index and open threads.
  Do not read topic files or write notes at start. Keep index work in
  the note change commands.
- Where: `loop/bin/loop`, `nav_start` and `nav_index`.
- Done when: with an index that differs from the topics, start prints
  the saved index and leaves it and Git status unchanged.

### D2 (P1) Give setup steps for an existing empty directory

- Change: accept `lead-2`. At start, report an existing notes directory
  without the notes layout as not set up and offer `navigator make` to
  set it up. Start does not write notes.
- Where: `loop/bin/loop`, `nav_start` and `nav_make`;
  `loop/roles/navigator.md`, `Start`.
- Done when: start with a set, empty directory gives the setup step
  without adding files. After `make`, `topic api` works.

### D3 (P1) Keep the last good path when place fails

- Change: accept `lead-3`. Set up the requested directory before saving
  it as the active notes path. Do not print success text when setup fails.
- Where: `loop/bin/loop`, `nav_place` and `nav_make`.
- Done when: after a good `place`, `place` on a regular file exits with a
  refusal, leaves the loop file unchanged, and the next start uses the
  good path.

### D4 (P1) Count only the Decisions part of each topic

- Change: accept `lead-4`. Count dated decision items only in
  `## Decisions`, not in other parts of a topic.
- Where: `loop/bin/loop`, `nav_index`.
- Done when: a topic with one dated item in `## Decisions` and one in
  `## References` still has one decision after the index is rebuilt.

### D5 (P2) Name only notes in the Git warning

- Change: accept `lead-5`. Limit the Git warning to `index.md`, `open.md`
  and the topic files for this notes directory. End the start output
  with the warning when there is one.
- Where: `loop/bin/loop`, `nav_git` and `nav_start`.
- Done when: with `.` as the notes directory, a changed `source.txt` is
  not in the warning, but a changed note is. Start prints the warning
  last. No warning appears for clean or ignored notes, or outside Git.

### D6 (P2) Start the navigator without an issue ID

- Change: accept `lead-6`. Say that the navigator takes no issue ID.
  When explicitly asked in words and invoke is on, run
  `blt-loop navigator` here in both `here` and `session` mode. Keep
  the refusal to start from words when invoke is off.
- Where: `loop/roles/invoke.md` and its test.
- Done when: the rendered rules give the exact no-ID command and do
  not tell the agent to ask for an ID for this role.

### D7 (P2) Test the main checkout as the base for notes

- Change: accept `lead-7`. Use a configured relative path that differs
  between the main and linked checkout, such as `nav-notes`. Keep
  coverage of `../notes` outside Git.
- Where: `tests/cli.rs`, `loop_navigator_finds_the_notes_directory`.
- Done when: the test passes with the right main checkout path and
  fails with the wrong linked worktree base. The README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All reproduced findings need changes. |

## Decided by the person

No contract change was requested or approved. Keep the start form
`blt-loop navigator` and the notes language in the person's loop file,
per project. No designer or architect step is needed before rework.

## Sources

- `.blt/docs/82e110affe/review/round-01/handoff.md`
- `.blt/docs/82e110affe/review/round-01/audit-lead.md`: `lead-1` through
  `lead-7` accepted as D1 through D7. No other auditor reports.
