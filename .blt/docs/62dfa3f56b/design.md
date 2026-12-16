# Design: B159

## Goal

Read what is in force first. Find old results when needed. Change or remove
one note without guessing which note the command will touch.

## Decisions

- Name the kind in `close`, `reopen`, `remove`, `rename` and the new `move`
  forms. A missing argument must not turn a command on one note into a
  command on its parent. Keep `done` and the old whole-topic `move`.
- Give each decision a number `N` unique in the notes. Keep it on close,
  reopen, move and rename; do not give it to another decision after remove.
  Use the topic and `N` for edits, not a text match. Keep thread IDs per
  chapter. This keeps selectors short and safe to copy.
- Closing a chapter or topic hides its notes from the open views; it does
  not change their own states. Reopen brings back only the notes that were
  open. This makes a close easy to undo.
- Use `show ... --history` for closed notes and `find TEXT` to find one
  line. Use `show chapter CHAPTER` to read without switching chapters.
- Use `decide TOPIC TEXT --replaces N` for a changed point. Only one
  decision in a chain made with `--replaces` can be open. The navigator
  chooses the point; the tool does not guess from text, even in old notes.
- When the current chapter closes or is removed, switch to `general`.
  Start and `use` always work with an open chapter.
- While paused, allow reads and removal but not `use`, `make` or `place`.
  `show chapter` lets the person read another chapter without a write.
- List each removed note by kind and ID or name, not by its text. Give the
  Git result per note so a mix of committed and uncommitted notes is clear.

## Views and states

Keep the start frame and order from `Nav::start` in `src/loop/navigate.rs`:
notes path, chapter list when there are chapters, current index and open
threads, role text and `Not committed:` when due. A closed chapter has no
count. A closed topic has no counts. The index counts only open notes.
Start still does not print topic bodies. Example rows:

```text
- general: project-wide notes (open threads: 0)
- release (current): Package the tool (open threads: 1)
- setup: closed 2026-12-12: Setup is in the README

--- index (release) ---

Topics:
- api: decisions 1, open threads 1; Keep old clients working
- cli: decisions 0, open threads 0
- docs: closed 2026-12-13: Help and README agree

Open threads: 1 (open.md)
```

`show TOPIC` prints the topic heading, its summary if set, its numbered
open decisions and its open threads. Keep the `Chapter:` header in chapter
mode. Example (format mark not shown):

```text
Chapter: release

# api

Summary: Keep old clients working

## Decisions

- 8 (2026-12-14): Keep v2 until B12 closes

Open threads of release.api:
- [ ] release.T3 2026-12-14 api: Check v2
```

Use `- none` in an empty decision or thread list, `- none` under `Topics:`
when there are no topics, and `Open threads: 0 (open.md)` in an empty index.
Keep the existing setup and bad-file messages. There is no loading view;
the command prints a result or a refusal.

Plain `show` on a closed topic or chapter succeeds with just its closed
row and a `Next:` for the same `show` with `--history`. If only the parent
chapter is closed, show its closing row instead; the `Next:` still points
to the requested topic's history. An open chapter shown by `show chapter`
looks like `use CHAPTER` without a write or `Not committed:` footer.

```text
- docs: closed 2026-12-13: Help and README agree
Next: blt-loop navigate show release.docs --history
```

`--history` prints only closed notes in the given scope, with the same
order as `find`. Chapter history includes all its topics and any old
threads left by a move; topic history includes only that topic and its
decisions and threads. Include notes
hidden by a closed parent, with a reason instead of their own close date
if they are still open in their own right. If a note has its own close
date, use that date. Show the original date and text of each decision and
thread. A replacement adds `; replaced by decision N` and a thread result
adds `; result: RESULT` to the close label when present. A thread moved by
1.5.x keeps its recorded destination in the close label as
`; moved to CHAPTER.TN`. Omit labels that do not apply.

```text
History of release.api:
- decision release.api 7 (2026-12-10; closed 2026-12-14; replaced by decision 8): Keep v1
- thread release.T1 in release.api (2026-12-11; closed 2026-12-12; result: done: B12): Check v1
```

For chapter and topic entries in history, use
`- chapter CHAPTER (closed DATE): SUMMARY` and
`- topic TOPIC (closed DATE): SUMMARY`. If a topic is hidden only by its
chapter, use `(closed by chapter CHAPTER)` and its open summary if set
(omit `: SUMMARY` if not). On decision and thread entries, use
`closed by chapter CHAPTER` or `closed by topic TOPIC` in place of
`closed DATE` if there is no close date of their own. Empty: print the same
`History of NAME:` heading and `- none`. History changes no file.

`find TEXT` matches a literal, case-sensitive part of a note's own name,
ID, text, summary or result. It prints one row per matching note, not its
parents or nearby notes. Search and display close summaries as well as
open summaries, but do not print a second, non-matching row for the same
note. Use the current names and full chapter prefix, even `general`.
For a matching chapter there is no topic. Sort by chapter (`general`
first), then put the chapter row first, then by topic, kind (topic,
decision, thread) and number. Example:

```text
- decision release.api 8 (open): Keep v2 until B12 closes
- thread release.T1 in release.api (closed): Check v1; result: done: B12
```

Use `- chapter CHAPTER (STATE): SUMMARY` and `- topic CHAPTER.TOPIC
(STATE): SUMMARY` for the other kinds; omit `: SUMMARY` if there is no
summary. In a closed chapter or topic row prefer the closing summary when
it matched; if only the open summary matched, show that summary. Use
`closed` for notes closed on their own, or `closed by chapter CHAPTER` /
`closed by topic CHAPTER.TOPIC` for notes hidden only by a parent. If both
parents are closed and the note has no close of its own, name the chapter
first. Empty: `No notes match.` Find changes no file.

## Texts

Use `blt-loop navigate` in help and the command's own launcher in `Next:`,
as in the current navigator. Use the same labels in usage, help and
`loop/README.md`. `TOPIC` is `[CHAPTER.]TOPIC`, `THREAD` is
`[CHAPTER.]THREAD`, and `N` is the decision number printed by `show`,
`--history` and `find`. Keep the old bare forms in `general` when there
are no chapters; require the chapter prefix for topic and thread
arguments when there are chapters. Use those labels in outputs too,
except `find`, which always gives the full path of each hit.

```text
topic TOPIC [TEXT]
decide TOPIC TEXT [--replaces N]
show TOPIC [--history]
show chapter CHAPTER [--history]
find TEXT
close chapter CHAPTER SUMMARY
close topic TOPIC SUMMARY
close decision TOPIC N
close thread THREAD [RESULT]
reopen chapter CHAPTER
reopen topic TOPIC
reopen decision TOPIC N
reopen thread THREAD
remove chapter CHAPTER
remove topic TOPIC
remove decision TOPIC N
remove thread THREAD
move decision FROM.TOPIC N TO.TOPIC
move thread THREAD TOPIC
rename chapter CHAPTER NEW
rename topic TOPIC NEW
pause
resume
```

In `move decision`, `FROM.TOPIC` and `TO.TOPIC` use the same topic rules
as `show`; the two topics can be in different chapters. `move FROM.TOPIC
TO` still moves a whole topic to chapter `TO`. Keep `make`, `place DIR`,
`chapter NAME TEXT`, `use CHAPTER`, `open TOPIC TEXT` and `done THREAD`.
`show chapter` and `show chapter --history` still work for a topic named
`chapter`. In help, spell out the optional chapter prefix. For `decide`, an argument
equal to `--replaces` is a flag unless after `--`. `decide TOPIC -- TEXT`
writes literal text without replacing. Quote the whole text if needed.

Success lines (`TARGET` is `chapter CHAPTER`, `topic TOPIC`,
`decision TOPIC N` or `thread THREAD`):

| Action | Line |
| --- | --- |
| Set a topic summary | `Topic TOPIC added: TEXT` or `Topic TOPIC updated: TEXT` |
| Add a decision | `Noted in TOPIC (decision N): TEXT` |
| Replace a decision | `Noted in TOPIC (decision NEW, replaces OLD): TEXT` |
| Close | `Closed TARGET` |
| Reopen | `Reopened TARGET` |
| Move a decision | `Moved decision FROM N to TO N` |
| Move a thread | `Moved thread THREAD to TOPIC` |
| Rename | `Renamed TARGET to NEW` (show the full new topic label for a topic) |
| Fall back after current chapter close or remove | `Current chapter is now general` |
| Pause | `Notes paused since TIMESTAMP` |
| Repeat pause | `Notes are already paused since TIMESTAMP` |
| Resume | `Notes resumed` |
| Repeat resume | `Notes are not paused` |
| Start while paused (after notes path) | `Paused: since TIMESTAMP (end with blt-loop navigate resume)` |

`topic TOPIC` without text keeps the old `Topic TOPIC added` or
`Topic TOPIC exists` line and does not clear the summary. `done THREAD`
uses the same close as `close thread THREAD` and keeps `THREAD is done`
on success. Pause time is UTC as `YYYY-MM-DDTHH:MM:SSZ`.

On remove, one row per removed note, parent before children:

```text
Removed topic release.docs. Git still has the old text.
Removed decision release.docs 9. Gone for good from the notes.
Removed thread release.T2. Git still has the old text.
```

`Git still has the old text.` means a local commit of these notes still
has text from that note. Check commits of the notes, not whether the file
is tracked, staged or ignored now. A commit with a different note that
has the same words does not count. `Gone for good from the notes.` also
covers text never committed and notes outside Git. This says nothing
about copies or backups outside the notes. If the Git check fails, refuse
before removing and print `blt-loop: cannot check Git history for DIR.`
Keep the `Not committed:` footer last whenever it is due.

Refusals use stderr, exit 2 and no change. Use the current name, ID and
path error texts where they fit (`deny`, `need_topic` and `not_thread` in
`src/loop/navigate.rs`). For new cases:

| Case | Line after `blt-loop: ` | `Next: blt-loop navigate ...` |
| --- | --- | --- |
| Paused write | `notes in DIR are paused since TIMESTAMP.` | `resume` |
| Closed parent blocks an action, or a closed chapter blocks `use` | `TARGET is closed.` | `reopen TARGET` |
| Already in that state | `TARGET is already open.` or `TARGET is already closed.` | — |
| Close summary missing, blank, too long or more than one line | `give a one-line summary of 1 to 150 characters for TARGET.` | `close TARGET SUMMARY` |
| An open thread blocks close | `TARGET has open threads.` | `show TOPIC` or `show chapter CHAPTER` |
| Try to close, remove or rename `general` | `chapter general cannot be closed.` / `removed.` / `renamed.` | — |
| Missing decision | `there is no decision N in TOPIC.` | `show TOPIC` (replace), `show TOPIC --history` (reopen), or both forms on one line with `, or ` (other edits) |
| Replacement target is closed | `decision TOPIC N is closed.` | `show TOPIC` |
| Reopen would leave two decisions in force | `decision TOPIC N is open in the same chain.` | `close decision TOPIC N` (the open decision) |
| Edit at an old thread ID after a whole-topic move | `THREAD was moved to NEW.` | Same command with `NEW` (not needed for `remove`, which removes the old row) |
| Reopen an old done thread with no topic | `there is no topic TOPIC for thread THREAD.` | `move thread THREAD TOPIC` |
| Destination name exists | `TARGET already exists.` (the destination) | — |
| Move thread to another chapter | `the new topic for THREAD must be in chapter CHAPTER.` | — |
| Move to the same place | `TARGET is already in DESTINATION.` | — |
| Empty search | `give text to find.` | `find TEXT` |

In the closed-parent row use the nearest blocker that can be reopened
now: the chapter first if both are closed. For an invalid kind, number,
flag or argument count, print usage. Keep current setup and write error
texts; do not print success rows on a failed or refused write.

## Interactions

- A close of a topic or chapter needs a nonblank, one-line summary of at
  most 150 characters. Keep the prior open summary or chapter text for
  reopen. A close of a decision takes no summary. A close of a thread
  takes an optional nonblank one-line result. Do not change the original
  date or text. When an ancestor is closed, reopen it first before close
  or reopen of a note within it. A chapter or topic close refuses if
  there is any open thread in it. Close and reopen never cascade.
- Replace only a decision open in the named topic, and add the new text
  and close the old decision in one step. Keep the replacement link by
  number even when a decision moves. A reopen refuses while another
  decision in that chain has its own state open, even under a closed
  parent. Removing a note does not let two surviving members of a chain
  be open. The navigator writes the full current choice, not a change
  that needs the old text.
- Move one decision or change a thread's topic in the same chapter. The
  source and destination containers must be open. The note may be open
  or closed; its state, number, dates, text and result stay. Keep the
  old whole-topic move between open chapters, including its new IDs for
  open threads in the target chapter and closed thread rows left in the
  old chapter. Edit a moved thread at its new ID; the old link is kept
  for history and can be removed on its own. An old done thread whose
  topic moved away can get a new topic in its own chapter before it is
  reopened. A move must not make a closed note open. Thread IDs are never reused in a
  chapter, including after remove, rename or removal and creation of a
  chapter with the same name.
- Rename open or closed chapters and topics. It keeps states, numbers,
  dates, summaries, results and free text. Use the new name in the
  current chapter marker, indexes, selectors and note links made by the
  tool. Do not rewrite free text. Refuse a taken name, open or closed.
- Remove only the named note, plus its notes if it is a topic or chapter,
  in both open views and history. Give no prompt. The navigator runs it
  only when asked and repeats the Git result. A failed write changes no
  file; rebuild affected indexes in the same step as the write.
- While paused, allow start, `show` (both forms, with or without
  `--history`), `find`, `pause`, `resume` and all `remove` forms.
  Block all other navigator commands that would set up or write notes or
  switch their path or current chapter, before looking up their targets.
  The pause holds in a second session. Never save the talk in another
  place unless the person asks. Tell the person at start that notes are
  paused, and resume only when the person asks.
- Read 1.5.x notes without a rewrite on reads. `show`, history and `find`
  give old decisions numbers that agree with the first edit. Old done
  and moved thread rows are closed, not open. Preserve their original
  text, dates, thread ID and any move link.
- In the navigator role, read `find` before `--history`; use history only
  when open notes are not enough. Keep only decisions in topics, not a
  log of rounds. Keep topic summaries true and propose a split around
  10-12 open decisions or when a topic has two areas. Close a decision,
  thread or topic by own judgment and say it in one line. Close a chapter
  only when asked. Write a close summary that lets a later session go on
  without reading the notes.

## Accessibility

One note per row, plain text in read order, and a word for each state;
no color, icons, tables in CLI output or need for a wide terminal.
Long note text can wrap on a phone. Show names and numbers as text that
can be copied. Offer one clear `Next:` for a blocked action when there
is one. Reading or writing needs no interactive prompt.

## Open questions

None.
