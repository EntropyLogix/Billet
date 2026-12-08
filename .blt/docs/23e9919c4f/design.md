# Design: B141

## Goal

Let the navigator remove mistakes (a topic, one decision, one thread, or a chapter) when the person asks, showing clearly what was removed and warning when notes are not in Git, and let the person pause and resume note writing across sessions via a file in the notes directory.

## Decisions

- **D1. Remove commands (`remove topic|decision|thread|chapter`):**
  - `blt-loop navigator remove topic [CHAPTER.]TOPIC`
  - `blt-loop navigator remove decision [CHAPTER.]TOPIC TEXT`
  - `blt-loop navigator remove thread [CHAPTER.]THREAD`
  - `blt-loop navigator remove chapter CHAPTER`
  Reason: fits B115's `[CHAPTER.]TOPIC` and `[CHAPTER.]THREAD` forms while naming the target kind explicitly so a chapter name, topic name, thread ID, and decision can never be confused, and forgetting a decision selector can never delete a whole topic.
- **D2. Selecting one decision (`remove decision [CHAPTER.]TOPIC TEXT`):** Match `TEXT` as a literal fixed-string substring against `- YYYY-MM-DD: ...` decision lines inside `## Decisions` (before the next `# ` or `## ` heading) in `topics/TOPIC.md`. Remove the line when exactly 1 decision matches, or remove the last match when all matching lines are byte-identical duplicates. Refuse without deleting anything when 0 lines match or 2 or more different lines match (printing the matching lines). Rebuild `index.md`. Reason: avoids off-by-one counting mistakes on unnumbered lists, works without changing `show` output, handles literal punctuation such as `(B12)`, and still removes pasted duplicate lines.
- **D3. Removing a topic, thread, or chapter:**
  - `remove topic`: deletes `topics/TOPIC.md`, deletes all threads of `TOPIC` (both `[ ]` and `[x]`) from that chapter's `open.md`, and rebuilds `index.md`.
  - `remove thread`: deletes the matching thread line (`[ ]` or `[x]`) from that chapter's `open.md` and rebuilds `index.md`. Case-folds only `t` -> `T` after the dot.
  - `remove chapter`: refuses `general`; deletes `chapters/CHAPTER/` and removes `chapters/` with `rmdir` if empty; if `current.md` named `CHAPTER`, rewrites `current.md` to `general` and prints `Current chapter is now general`.
  Reason: leaves no orphan threads or dangling current chapter, and returns cleanly to `general` single-chapter mode when the last extra chapter is removed.
- **D4. Non-Git warning on removal:** Every `remove` command prints each item it removed (with the chapter name and full `CHAPTER.TN` thread IDs when notes have chapters, matching B115). When the notes directory is outside Git or ignored by Git (`git check-ignore`), append `Notes are not in Git; this removal cannot be undone.` When in Git and not ignored, print `Not committed: ...` as usual. Reason: warns the person whenever Git cannot bring back removed notes.
- **D5. Pause and resume commands (`pause`, `resume`) and `paused.md`:**
  - `blt-loop navigator pause` writes `$NAV_DIR/paused.md` with line 1 `<!-- blt-loop navigator v1 -->` and line 2 the UTC ISO-8601 timestamp `YYYY-MM-DDTHH:MM:SSZ`. Calling `pause` while already paused keeps the original timestamp and prints `Notes are already paused since TIMESTAMP` (exit 0).
  - `blt-loop navigator resume` deletes `paused.md` and prints `Notes resumed` (or `Notes are not paused` when not paused, exit 0).
  - `nav_layout` validates `paused.md` with the same foreign-file check as `about.md` and `current.md`, and `nav_git` covers `paused.md`.
  Reason: short one-word commands; keeping state in the notes root applies across all navigator sessions and restarts while keeping foreign-file safety.
- **D6. Commands refused vs allowed while paused:**
  - Checked right after `nav_need_dir`, before target lookup.
  - **Refused while paused** (stderr, exit 2, with `Next: blt-loop navigator resume`): every command that adds to the notes — `topic`, `decide`, `open`, `done`, `chapter`, `move`.
  - **Allowed while paused:** commands that add nothing — reading (`blt-loop navigator` / `start`, which prints `Paused: since TIMESTAMP (end with blt-loop navigator resume)`, and `show [CHAPTER.]TOPIC`), `pause`, `resume`, `place DIR` (changes only the loop file when the target notes directory already exists), `make` (no-op when already set up), `use CHAPTER`, and all `remove` commands (`remove topic`, `remove decision`, `remove thread`, `remove chapter`).
  Reason: blocks adding new notes while paused while letting the person switch chapters, read notes, and remove a mistake without resuming first.
- **D7. Role text (`loop/roles/navigator.md`) and `loop/README.md`:** Build on B115's `loop/roles/navigator.md` in Basic English with zero example chapter names. Add rules for: running `remove` only when the person says so; pausing on request and resuming on request (noting pause state at start, and while paused not putting the talk in other places either — issue notes, `blt remember`, commits, or other files — unless the person asks); and keeping threads independent of issues unless the person says yes to adding an issue or its number. Update `loop/README.md` (`## Navigator`) and `loop/bin/loop` usage (`usage()` and `NAV_USAGE`); keep `loop/SKILL.md` unchanged. Reason: keeps role guidance brief, clear, and aligned with B115.

## Views and states

### 1. `blt-loop navigator remove topic [CHAPTER.]TOPIC`

- **With chapters (topic has open and done threads, in Git):**
  ```text
  Removed topic auth.api
  Removed thread auth.T1 (2026-12-06 api: Check v2)
  Removed thread auth.T2 (2026-12-07 api: Ask about v3)
  Not committed: chapters/auth/index.md, chapters/auth/open.md, chapters/auth/topics/api.md
  ```
- **Without chapters (0 threads, not in Git):**
  ```text
  Removed topic api
  Notes are not in Git; this removal cannot be undone.
  ```

### 2. `blt-loop navigator remove decision [CHAPTER.]TOPIC TEXT`

- **With chapters (in Git):**
  ```text
  Removed decision from auth.api: 2026-12-08: Drop XML (B22)
  Not committed: chapters/auth/index.md, chapters/auth/topics/api.md
  ```
- **Without chapters (not in Git):**
  ```text
  Removed decision from api: 2026-12-08: Drop XML (B22)
  Notes are not in Git; this removal cannot be undone.
  ```
- **Ambiguous match (2 or more distinct decisions match; stderr, exit 2; nothing deleted):**
  ```text
  blt-loop: 2 decisions in auth.api match "JSON"; give more of the line:
    - 2026-12-07: Use JSON for errors (B19)
    - 2026-12-08: Use JSON for config (B24)
  ```
- **No match (stderr, exit 2; nothing deleted):**
  ```text
  blt-loop: no decision in auth.api matches "XML".
  Next: blt-loop navigator show auth.api
  ```
  (Without chapters, omits `auth.`.)

### 3. `blt-loop navigator remove thread [CHAPTER.]THREAD`

- **With chapters (works for `[ ]` and `[x]` threads):**
  ```text
  Removed thread auth.T2: 2026-12-07 api: Ask about v3
  ```
- **Without chapters (not in Git):**
  ```text
  Removed thread T2: 2026-12-07 api: Ask about v3
  Notes are not in Git; this removal cannot be undone.
  ```
- Prints `Not committed: ...` when in Git and not ignored.

### 4. `blt-loop navigator remove chapter CHAPTER`

- **Removing a non-current chapter (in Git):**
  ```text
  Removed chapter billing
  Not committed: chapters/billing/about.md, chapters/billing/index.md, chapters/billing/open.md
  ```
- **Removing the current chapter (not in Git):**
  ```text
  Removed chapter billing
  Current chapter is now general
  Notes are not in Git; this removal cannot be undone.
  ```

### 5. `blt-loop navigator pause` and `blt-loop navigator resume`

- **`pause` (first time):**
  ```text
  Notes paused since 2026-12-08T18:55:23Z
  ```
  (Followed by `Not committed: paused.md` when in Git.)
- **`pause` (already paused):**
  ```text
  Notes are already paused since 2026-12-08T18:55:23Z
  ```
  (Keeps the existing timestamp; followed by `Not committed: ...` when in Git.)
- **`resume` (was paused):**
  ```text
  Notes resumed
  ```
  (Followed by `Not committed: ...` when in Git.)
- **`resume` (not paused):**
  ```text
  Notes are not paused
  ```

### 6. `blt-loop navigator` (`start`) while paused

- **No chapters:**
  ```text
  Role:  navigator
  Root:  /path/to/project
  Notes: /path/to/notes (default)
  Paused: since 2026-12-08T18:55:23Z (end with blt-loop navigator resume)

  --- index ---
  ...
  ```
- **With chapters:**
  ```text
  Role:  navigator
  Root:  /path/to/project
  Notes: /path/to/notes (default)
  Chapter: billing — Payment flow
  Paused: since 2026-12-08T18:55:23Z (end with blt-loop navigator resume)

  --- chapters ---
  ...
  ```
- Index and open threads print as normal.

### 7. Adding command while paused (stderr, exit 2)

For any command that adds to the notes (`topic`, `decide`, `open`, `done`, `chapter`, `move`):

```text
blt-loop: notes in DIR are paused since 2026-12-08T18:55:23Z.
Next: blt-loop navigator resume
```

### 8. Refusals (stderr, exit 2)

| Case | `blt-loop:` line | Second line |
| --- | --- | --- |
| Adding command while paused (`topic`, `decide`, `open`, `done`, `chapter`, `move`) | `notes in DIR are paused since TIMESTAMP.` | `Next: blt-loop navigator resume` |
| Unknown `remove` target | `unknown remove target "X".` | `$NAV_USAGE` |
| Bare topic in `remove topic` / `remove decision` with chapters | `these notes have chapters; name the chapter for topic TOPIC.` | `Next: blt-loop navigator remove topic CHAPTER.TOPIC` / `remove decision CHAPTER.TOPIC TEXT` |
| Bare `T3` in `remove thread` with chapters | `these notes have chapters; give the full thread ID, not T3.` | `Next: blt-loop navigator remove thread CHAPTER.T3` |
| Bad thread format in `remove thread` | Same as `done` (B115) | `$NAV_USAGE` |
| Unknown chapter (`remove chapter` / `remove ... CHAPTER.*`) | `there is no chapter NAME in DIR.` | `Next: blt-loop navigator chapter NAME TEXT` |
| Unknown topic (`remove topic` / `remove decision`) | Same as B115 (`there is no topic ...`) | `Next: blt-loop navigator topic ...` |
| Unknown thread (`remove thread`) | Same as `done` (B115) | (none) |
| `remove decision` 0 matches | `no decision in [CHAPTER.]TOPIC matches "TEXT".` | `Next: blt-loop navigator show [CHAPTER.]TOPIC` |
| `remove decision` 2+ distinct matches | `N decisions in [CHAPTER.]TOPIC match "TEXT"; give more of the line:` | indented `- ...` matching lines |
| `remove chapter general` | `chapter general cannot be removed.` | (none) |
| Foreign or invalid `paused.md` | `the file PATH was not made by blt-loop.` | `Next: blt-loop navigator place DIR` |

### 9. Usage and docs

- `loop/bin/loop` internal forms added under `usage()`:
  ```text
  blt-loop navigator remove topic [CHAPTER.]TOPIC
  blt-loop navigator remove decision [CHAPTER.]TOPIC TEXT
  blt-loop navigator remove thread [CHAPTER.]THREAD
  blt-loop navigator remove chapter CHAPTER
  blt-loop navigator pause
  blt-loop navigator resume
  ```
- `NAV_USAGE` adds:
  `remove topic [CHAPTER.]TOPIC | remove decision [CHAPTER.]TOPIC TEXT | remove thread [CHAPTER.]THREAD | remove chapter CHAPTER | pause | resume`
- `loop/SKILL.md` keeps `navigator` unchanged.

## Texts

### `loop/roles/navigator.md`

Verbatim Basic English text building on B115 (zero example chapter names; only `general` and uppercase placeholders):

```markdown
# Role: navigator

You work with the person in one long session over the whole project. Role
sessions do one piece of work each; you keep the direction: what was
decided and why, what is open, what comes next. You do not do role work
unless the person asks.

## Start

1. Read the output above: where the notes are, the chapter list when the
   notes have chapters, and the index and open threads of the current
   chapter. Read a topic (`{{LOOP}} navigator show TOPIC` or
   `CHAPTER.TOPIC`) only when the talk comes to it. Do not read notes of
   other chapters at start.
2. Read the repository rules (AGENTS.md and what it names) and
   `{{BLT}} recall`.
3. If the notes directory does not exist, ask the person: make it there
   (`{{LOOP}} navigator make`), or name another place (`{{LOOP}} navigator
   place DIR`). If it exists but is not set up, ask the person before you
   set it up (`{{LOOP}} navigator make`). If the tool refuses the notes,
   tell the person which file it names and ask for another place.
4. Give the person, in a few lines, the open threads and what is next. If
   the notes are paused, say so and since when.

## In the talk

- Before you say how something is, check it: read the file, the issue, the
  status or Git, and say what you checked.
- Give one recommendation with its reason, not a list of equal options.
  The person decides.
- When a loop role asks the person a question, explain it in plain words,
  with an example from this project, and give your advice. Then give the
  exact answer text to pass word for word. Never pass an answer the person
  did not agree to.
- Keep each answer short. Do not run loops or long work yourself unless the
  person asks.
- If the person starts a loop role in this navigator session, warn first:
  role work fills the navigator's context; propose another session; go on
  only if the person says so.

## Chapters

- The root notes directory is chapter `general`. Other chapters hold notes
  for one area of the project.
- Change the current chapter when the talk comes to another chapter, or when
  the person asks (`{{LOOP}} navigator use CHAPTER`).
- Make a chapter with a name and one line about it when the person agrees
  (`{{LOOP}} navigator chapter NAME TEXT`). Use lowercase letters, digits
  and `-`, at most 40 characters. You can change the line later with the
  same command.
- When the notes have chapters, give the chapter of the talk in every
  command (`CHAPTER.TOPIC` and `CHAPTER.T3`), even for `general`. When the
  person says `T3`, make `CHAPTER.T3` from the chapter of the talk.
- When a topic in `general` or another chapter is about one area of the
  project and has many decisions, propose to move it to a chapter. With the
  person's yes, run `{{LOOP}} navigator move FROM.TOPIC TO`.

## Notes

- There is no fixed list of topics. When the talk comes to an area that
  no topic covers, make a topic yourself (`{{LOOP}} navigator topic NAME`
  or `CHAPTER.NAME`) and say it in one line. First read the index: use a
  topic that is already there when it fits. A name is short, lowercase,
  with `-` between words.
- Record results, not the talk: a decision (what, why, links to issues), a
  thread to come back to, a thread that is done:
  - `{{LOOP}} navigator decide TOPIC TEXT` (or `CHAPTER.TOPIC`)
  - `{{LOOP}} navigator open TOPIC TEXT` (or `CHAPTER.TOPIC`)
  - `{{LOOP}} navigator done THREAD` (or `CHAPTER.T3`)
- Run remove commands only when the person says so, and say what was
  removed (and the non-Git warning when printed):
  - `{{LOOP}} navigator remove topic TOPIC` (or `CHAPTER.TOPIC`)
  - `{{LOOP}} navigator remove decision TOPIC TEXT` (or `CHAPTER.TOPIC`)
  - `{{LOOP}} navigator remove thread THREAD` (or `CHAPTER.T3`)
  - `{{LOOP}} navigator remove chapter CHAPTER`
- When the person says not to write notes, run `{{LOOP}} navigator pause`.
  When the person says writing may go on again, run
  `{{LOOP}} navigator resume`. While the notes are paused, do not put the
  talk in other places either (issue notes, `{{BLT}} remember`, commits,
  other files), unless the person asks.
- Write notes in Basic English, unless the repository rules or the person
  say other. Use few words, with one meaning.
- A decision is one line: what, why in a few words, and links to issues.
  Do not copy the issue text. If a decision changes, say which one it
  replaces.
- A thread is one line: what to come back to, and when or after what.
- Record when it happens, without being asked, and say it in one line:
  `noted in TOPIC: TEXT` (or `CHAPTER.TOPIC: TEXT`).
- Do not record secrets, personal data, or words about other people.
- When the tool says notes are not committed, tell the person. Commit only
  when the person asks.

## Issues

- A thread is a note of the talk and stands alone. When a thread is work
  to do and the project tracks work in an issue tracker (its rules say
  so), you may ask the person whether to add an issue too; add none
  without a yes. When an issue for the thread is added or already exists,
  you may ask whether to add its number to the thread.
- Add an issue when the person asks or agrees (`{{BLT}} add`); else propose
  it with `--proposed`. The description is a contract: what is wrong, what
  must change, when it is done. Keep reasons from the talk in the notes, not
  in the contract, so that roles do not build on them.
- Before you change a description, read the issue and pass its hash
  (`{{BLT}} update ID --body - --if-hash HASH`).
- Do not change the description of an issue that a role session works on;
  add a note (`{{BLT}} note ID --by navigator TEXT`) for the next role.
- Commit only when the person asks. A commit has only the files of its
  task.
```

### File template: `paused.md`

```markdown
<!-- blt-loop navigator v1 -->
2026-12-08T18:55:23Z
```

### `loop/README.md` (`## Navigator`)

Update the `Navigator` section in Basic English to explain:
- the four `remove` commands (`topic`, `decision`, `thread`, `chapter`), that `remove chapter` sets `current.md` back to `general` if the removed chapter was current, and the warning when notes are not in Git;
- `pause` and `resume` (`paused.md` in the notes directory), that `start` shows the pause, reading, `use`, and all `remove` commands stay usable while commands that add to the notes (`topic`, `decide`, `open`, `done`, `chapter`, `move`) refuse with `Next: blt-loop navigator resume`, that the pause holds across sessions and restarts, and that while paused the navigator does not put the talk in other places unless asked;
- that a thread stands alone and the navigator asks before adding an issue for a thread or adding an issue number to a thread.

## Interactions

1. **Removing notes:** The person asks to remove a mistake. The navigator runs the matching `remove` command (`topic`, `decision`, `thread`, or `chapter`) and reports what was removed (plus the non-Git warning if printed). The navigator never deletes notes unasked.
2. **Ambiguous decision removal:** If two or more different lines in `## Decisions` contain `TEXT`, the tool deletes nothing and prints the matching lines so the person can give a longer text.
3. **Pausing note writing:** The person says not to write notes until they say. The navigator runs `pause`, creating `paused.md`. Every session's `start` prints `Paused: since TIMESTAMP (end with blt-loop navigator resume)` and commands that add to the notes refuse across all sessions and restarts, while reading, `use`, and `remove` commands still work (so the person can remove a mistake while paused). While paused, the navigator does not put the talk in other places either unless asked.
4. **Resuming note writing:** The person says writing may go on again. The navigator runs `resume`, deleting `paused.md`, and writing works again.
5. **Threads and issues:** Threads are notes of the talk and stand alone. When a thread describes work in a project with an issue tracker, the navigator may ask whether to add an issue too (never adding one without a yes) and whether to add an existing or new issue number to the thread.

## Accessibility

- Plain text CLI output with no colour and no tables; every refusal begins with `blt-loop:`, exits `2`, and ends with one `Next:` command where recoverable.
- Every removal echoes the removed item text (topic, decision, thread line, or chapter name) so screen-reader users and people without Git know exactly what changed.

## Open questions

None.
