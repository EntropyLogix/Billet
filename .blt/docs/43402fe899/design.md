# Design: B115

## Goal

Split navigator notes into chapters so `start` loads only the current chapter's index and open threads plus a short list of all chapters. Pre-existing notes (with no chapter other than `general`) stay valid and work as before. When chapters exist, every read and write command names the chapter explicitly so concurrent navigator sessions never write to the wrong chapter.

## Decisions

- **D1. Command names:** `chapter NAME TEXT` (add a chapter or change its one-line description, including `general`), `use CHAPTER` (set the current chapter and print its index and open threads), `move FROM.TOPIC TO` (move one topic between any two chapters, `general` included). Reason: short one-word Basic English verbs matching `make`, `place`, `topic`, `decide`, `open`, `done`, `show`; keeps create/describe separate from changing the current chapter so only `use` writes the kept current chapter.
- **D2. Qualified names `CHAPTER.TOPIC` and `CHAPTER.TN`:** `topic`, `decide`, `open`, and `show` take `[CHAPTER.]TOPIC`; `done` takes `[CHAPTER.]THREAD`. When at least one chapter directory exists under `chapters/`, the chapter prefix is required (even for `general`); bare topic names and bare `T3` are refused with a `Next:` line showing the full form. When no chapter other than `general` exists, bare `TOPIC` and `T3` work as before (and `general.TOPIC` / `general.T3` are also accepted). Reason: one uniform dot syntax matching `CHAPTER.T3`, unambiguous with unquoted multi-word `TEXT` in `decide`/`open`, and safe across two concurrent sessions.
- **D3. Chapter name rules:** `[a-z0-9][a-z0-9-]{0,39}` (same as topic names; no `.` or uppercase). `general` is the reserved name of the root chapter and never has a `chapters/general/` directory. In `done CHAPTER.t3`, normalize only the thread part after the dot (`t3` -> `T3`), never the chapter name. Reason: consistent with topic names and makes `CHAPTER.TOPIC` / `CHAPTER.T3` parsing unambiguous.
- **D4. Disk layout and foreign-file safety:** The notes root directory is chapter `general` (`index.md`, `open.md`, `topics/*.md`, optional `about.md`); other chapters live in `chapters/NAME/` (`about.md`, `index.md`, `open.md`, `topics/*.md`). The kept current chapter is stored in `current.md` in the notes root. Every managed file (`about.md`, `current.md`, chapter `index.md`, `open.md`, `topics/*.md`) starts with `<!-- blt-loop navigator v1 -->` on line 1. `about.md` holds the one-line description on line 2; `current.md` holds the current chapter name on line 2. When root `about.md` is absent, `general` shows `project-wide notes`. When `current.md` is absent, `start` uses `general` without writing `current.md`. Each chapter keeps per-chapter `T1`, `T2`, ... lines in its own `open.md`. Reason: pre-B115 notes stay valid with no move, each chapter has the same structure as now, and layout checks protect against foreign files.
- **D5. When notes have chapters:** Notes have chapters if and only if at least one chapter directory exists under `chapters/`. An absent or empty `chapters/` directory (even if `about.md` or `current.md` exists for `general`) counts as no chapters other than `general`, so all commands and outputs behave as before B115. Reason: preserves all existing behavior when there is only `general`.
- **D6. Tool output with chapters:** When notes have chapters, every line of tool output names the chapter, and every printed thread ID uses the full `CHAPTER.TN` form (including `general.TN`). In `start`, `--- chapters ---` lists `general` first, then other chapters sorted in C locale order, marking only the current chapter with `(current)` and showing open thread counts read from each chapter without reading or printing other chapters' topics or threads. Reason: makes the target chapter and thread ID visible on every line and keeps `start` small.
- **D7. Moving a topic (`move FROM.TOPIC TO`):** Requires explicit `FROM.TOPIC` and `TO`. Refuses if `FROM` equals `TO`, if either chapter does not exist, if `TOPIC` is missing in `FROM`, or if `TOPIC` already exists in `TO`. Moves `topics/TOPIC.md` whole (byte-for-byte). In `FROM`'s `open.md`, marks each open (`- [ ]`) thread of `TOPIC` as `- [x] TM ORIG-DATE TOPIC: TEXT (moved to TO.TN TODAY)` (leaving already-done `- [x]` threads untouched) and appends `- [ ] TN ORIG-DATE TOPIC: TEXT` to `TO`'s `open.md` (keeping the original open date and assigning the next free number in `TO`). Rebuilds `index.md` of both `FROM` and `TO`. Running `done` on a moved thread refuses and gives a `Next:` line with the new `TO.TN` ID. Reason: keeps full history and original thread age, prevents silent overwrites, and guides the agent if it uses an old thread ID.
- **D8. Git reporting (`Not committed:`):** Extend the Git status pathspec to cover root `about.md`, `current.md`, `chapters/*/{about.md,index.md,open.md}`, and `chapters/*/topics/*.md`, so uncommitted changes in any chapter are reported. Reason: keeps B113's Git reporting accurate across chapters.
- **D9. Role text and no example chapter names:** Update `loop/roles/navigator.md` in Basic English with a `## Chapters` section and a warning in `## In the talk` before starting a loop role in a navigator session. Use zero example chapter names in `loop/roles/navigator.md` (only `general` and uppercase placeholders `CHAPTER`, `NAME`, `FROM`, `TO`). Keep `loop/SKILL.md` unchanged; update `loop/bin/loop` usage and `loop/README.md` (`## Navigator`). Reason: stops agents from copying example chapter names into projects and keeps `SKILL.md` short.

## Views and states

### 1. `blt-loop navigator` (`start`)

**No chapters other than `general`:** identical to B113 (no `Chapter:` line, no `--- chapters ---`, prints `--- index ---` and `--- open threads ---` with bare thread IDs such as `T2`).

**With chapters:**

```text
Role:  navigator
Root:  /path/to/project
Notes: /path/to/notes (default)
Chapter: billing — Payment flow

--- chapters ---

- general: project-wide notes (open threads: 1)
- auth: Authentication and login (open threads: 2)
- billing (current): Payment flow (open threads: 0)

--- index (billing) ---

<!-- blt-loop navigator v1 -->
# Notes index

Made by blt-loop navigator. Do not edit.

Topics:
- none

Open threads: 0 (open.md)

--- open threads (billing) ---

- none

--- instructions ---
...
```

When the current chapter has open threads, each line under `--- open threads (CHAPTER) ---` uses the full thread ID (for example `- [ ] billing.T1 2026-12-08 invoice: Check tax rules`).

**Other states:**
- Notes directory missing, not set up, or contains foreign files: same as B113.
- `current.md` names a chapter that does not exist (stderr, exit 2):
  ```text
  blt-loop: current chapter NAME does not exist in DIR.
  Next: blt-loop navigator use general
  ```
- Uncommitted files in Git: `Not committed: ...` at the end, as in B113.

### 2. `blt-loop navigator chapter NAME TEXT`

- **New chapter** (for example `chapter auth Authentication and login`; creates `chapters/auth/{about.md,index.md,open.md,topics/}`; never writes `current.md`):
  ```text
  Chapter auth added: Authentication and login
  ```
- **Existing chapter** (including `general`, updates `about.md`):
  ```text
  Chapter auth updated: Authentication and login
  ```
  ```text
  Chapter general updated: Project-wide decisions
  ```
- Followed by `Not committed: ...` when in Git.

### 3. `blt-loop navigator use CHAPTER`

Writes `current.md` with `CHAPTER`.

- **With chapters:**
  ```text
  Chapter: auth — Authentication and login

  --- index (auth) ---

  <!-- blt-loop navigator v1 -->
  # Notes index

  Made by blt-loop navigator. Do not edit.

  Topics:
  - tokens: decisions 1, open threads 1

  Open threads: 1 (open.md)

  --- open threads (auth) ---

  - [ ] auth.T1 2026-12-08 tokens: Rotate keys before launch
  ```
  (Prints `- none` when the chapter has no open threads.)
- **No chapters other than `general` (`use general`):**
  ```text
  Chapter: general

  --- index ---

  <contents of index.md>

  --- open threads ---

  <open threads with bare IDs, or - none>
  ```
- Followed by `Not committed: ...` when in Git.

### 4. `topic`, `decide`, `open`, `done`, `show`

- **No chapters other than `general`:** identical to B113 (`Topic api added`, `Noted in api: ...`, `Opened T1 in api: ...`, `T1 is done`, `show api` without `Chapter:` header and with bare `T1`). Accepts `general.TOPIC` and `general.T1` as well as bare `TOPIC` and `T1`.
- **With chapters** (every command requires `CHAPTER.TOPIC` or `CHAPTER.TN`; never reads `current.md`; every output line names the chapter):
  - `blt-loop navigator topic auth.tokens`:
    - New: `Topic auth.tokens added`
    - Existing: `Topic auth.tokens exists`
  - `blt-loop navigator decide auth.tokens Keep v1`:
    ```text
    Noted in auth.tokens: Keep v1
    ```
  - `blt-loop navigator open auth.tokens Check v2`:
    ```text
    Opened auth.T1 in auth.tokens: Check v2
    ```
  - `blt-loop navigator done auth.T1` (also accepts `auth.t1`):
    ```text
    auth.T1 is done
    ```
  - `blt-loop navigator show auth.tokens`:
    ```text
    Chapter: auth

    <!-- blt-loop navigator v1 -->
    # tokens

    ## Decisions

    - 2026-12-08: Keep v1

    Open threads of auth.tokens:
    - [ ] auth.T1 2026-12-08 tokens: Check v2
    ```
    (Prints `- none` when the topic has no open threads.)
- Each write command ends with `Not committed: ...` when in Git.

### 5. `blt-loop navigator move FROM.TOPIC TO`

- **Success with open threads:**
  ```text
  Moved topic general.api to backend.api
  Moved thread general.T2 to backend.T1
  Moved thread general.T4 to backend.T2
  ```
- **Success with no open threads:**
  ```text
  Moved topic general.api to backend.api
  ```
- **Result on disk:**
  - `topics/api.md` moves whole from source chapter to target chapter.
  - In `FROM`'s `open.md`, each open thread of `api` becomes:
    `- [x] T2 2026-12-06 api: Check v2 (moved to backend.T1 2026-12-08)`
    (Already-done `- [x]` threads stay in `FROM`'s `open.md` unchanged.)
  - In `TO`'s `open.md`, each moved thread is appended at the end with its original open date and the next free number in `TO`:
    `- [ ] T1 2026-12-06 api: Check v2`
  - `index.md` is rebuilt in both `FROM` and `TO`.
- Followed by `Not committed: ...` when in Git.

### 6. Refusals (stderr, exit 2)

| Case | `blt-loop:` line | Second line |
| --- | --- | --- |
| Invalid chapter name | `"BAD" is not a chapter name: use lowercase letters, digits and -, at most 40.` | `$NAV_USAGE` |
| Invalid topic name | `"BAD" is not a topic name: use lowercase letters, digits and -, at most 40.` | `$NAV_USAGE` |
| Bare topic when chapters exist (`topic`/`decide`/`open`/`show`) | `these notes have chapters; name the chapter for topic TOPIC.` | `Next: blt-loop navigator CMD CHAPTER.TOPIC ...` |
| Bare `T3` in `done` when chapters exist | `these notes have chapters; give the full thread ID, not T3.` | `Next: blt-loop navigator done CHAPTER.T3` |
| Bad thread format (with chapters) | `"BAD" is not a thread: give CHAPTER.T3.` | `$NAV_USAGE` |
| Bad thread format (no chapters) | `"BAD" is not a thread: give T and its number, for example T3.` | `$NAV_USAGE` |
| Unknown chapter | `there is no chapter NAME in DIR.` | `Next: blt-loop navigator chapter NAME TEXT` |
| Unknown topic (with chapters, or in `move`) | `there is no topic TOPIC in chapter CHAPTER of DIR.` | `Next: blt-loop navigator topic CHAPTER.TOPIC` |
| Unknown topic (no chapters) | `there is no topic TOPIC in DIR.` | `Next: blt-loop navigator topic TOPIC` |
| Unknown thread (with chapters) | `there is no thread CHAPTER.TN in chapter CHAPTER.` | (none) |
| Unknown thread (no chapters) | `there is no thread TN in open.md.` | (none) |
| Thread already done (with chapters) | `CHAPTER.TN is already done.` | (none) |
| Thread already done (no chapters) | `TN is already done.` | (none) |
| Thread was moved (`done`) | `CHAPTER.TN was moved to DEST.TM.` | `Next: blt-loop navigator done DEST.TM` |
| `move` missing `FROM.` | `name the source chapter and topic as FROM.TOPIC.` | `Next: blt-loop navigator move FROM.TOPIC TO` |
| `move` same chapter | `topic TOPIC is already in chapter CHAPTER.` | (none) |
| `move` target topic exists | `topic TOPIC already exists in chapter TO.` | (none) |
| `start` missing current chapter | `current chapter NAME does not exist in DIR.` | `Next: blt-loop navigator use general` |
| Foreign or invalid file | `the file PATH was not made by blt-loop.` | `Next: blt-loop navigator place DIR` |

### 7. Usage and docs

- `loop/bin/loop` internal forms under `usage()`:
  ```text
  blt-loop navigator make
  blt-loop navigator place DIR
  blt-loop navigator chapter NAME TEXT
  blt-loop navigator use CHAPTER
  blt-loop navigator topic [CHAPTER.]NAME
  blt-loop navigator decide [CHAPTER.]TOPIC TEXT
  blt-loop navigator open [CHAPTER.]TOPIC TEXT
  blt-loop navigator done [CHAPTER.]THREAD
  blt-loop navigator show [CHAPTER.]TOPIC
  blt-loop navigator move FROM.TOPIC TO
  ```
  Implementation note: check `tests/cli.rs` (`loop_usage_matches_skill_and_docs`), where `expand()` splits `[CHAPTER.]NAME` as optional bracketed text and `internal_forms` lists the exact internal usage strings.
- `NAV_USAGE`:
  ```text
  usage: blt-loop navigator, or blt-loop navigator make | place DIR | chapter NAME TEXT | use CHAPTER | topic [CHAPTER.]NAME | decide [CHAPTER.]TOPIC TEXT | open [CHAPTER.]TOPIC TEXT | done [CHAPTER.]THREAD | show [CHAPTER.]TOPIC | move FROM.TOPIC TO
  ```
- `loop/SKILL.md` keeps `navigator` unchanged.

## Texts

### `loop/roles/navigator.md`

Verbatim Basic English text (zero example chapter names; only `general` and uppercase placeholders):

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
4. Give the person, in a few lines, the open threads and what is next.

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

### File templates

- `about.md` (root `about.md` for `general`, and `chapters/NAME/about.md` for every other chapter):
  ```markdown
  <!-- blt-loop navigator v1 -->
  TEXT
  ```
- `current.md` (in the notes root; created/updated only by `use`):
  ```markdown
  <!-- blt-loop navigator v1 -->
  CHAPTER
  ```

### `loop/README.md` (`## Navigator`)

Update the `Navigator` section in Basic English to explain:
- chapters (`general` in the root directory, other chapters under `chapters/NAME/` with `about.md`, `index.md`, `open.md`, `topics/`);
- `current.md` kept by `use` and read only by `start`, while every read/write command requires `CHAPTER.TOPIC` or `CHAPTER.T3` once chapters exist;
- the new commands (`chapter NAME TEXT`, `use CHAPTER`, `move FROM.TOPIC TO`) and the `[CHAPTER.]` forms of `topic`, `decide`, `open`, `done`, `show`;
- moving a topic moves its file, marks its open threads `(moved to CHAPTER.TN DATE)` in the old chapter, opens them with new numbers in the new chapter, and rebuilds both indexes;
- the warning before running a loop role inside a navigator session.

## Interactions

1. **Session start (`blt-loop navigator`):** `start` reads `current.md` (or defaults to `general`), reads the chapter list (`about.md` and open thread count per chapter), and prints only the current chapter's `index.md` and open threads.
2. **Switching chapters:** When the talk moves to another chapter or the person asks, the navigator runs `use CHAPTER`, which updates `current.md` and prints that chapter's index and open threads.
3. **Concurrent safety:** `topic`, `decide`, `open`, `done`, `show`, and `move` never read `current.md`. Once chapters exist, they require an explicit chapter prefix (`CHAPTER.TOPIC` or `CHAPTER.T3`), so two navigator sessions working in different chapters never touch each other's notes.
4. **Creating a chapter:** The navigator proposes a chapter name and one-line description when needed, and runs `chapter NAME TEXT` only when the person agrees. It runs `use NAME` afterward if the talk switches to that chapter.
5. **Moving a topic:** When a topic grows around one project area, the navigator proposes moving it; with the person's agreement, it runs `move FROM.TOPIC TO`.
6. **Starting a loop role in a navigator session:** If the person starts a loop role inside the navigator session, the navigator warns first that role work fills the navigator's context, proposes another session, and proceeds only if the person says so.

## Accessibility

- Plain text CLI output with no colour and no tables; linear `Key: value` lines and bullet lists work cleanly in narrow terminals and screen readers.
- Every refusal starts with `blt-loop:`, exits with code `2` (`0` on success), and gives one concrete `Next:` line whenever a command fixes the problem.
- Every output line and thread ID names its chapter when chapters exist, so screen-reader and terminal history users never have to scroll back to see which chapter changed.

## Open questions

None.
