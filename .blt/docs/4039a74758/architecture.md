# Architecture: B295

## Goal

One simple way to give the navigator its past talk: `navigate` gives the
notes, `navigate load [DAYS]` gives the notes and the talk in one file to
read. `save`, numbered states, `load N`, `--talk`, `load_talk`, `pause`
and `resume` go. After a compaction, a Claude Code hook (other agents: the
role text) makes the navigator load the last 2 days again. No word of the
person or the navigator is lost on the way from transcript to day file.

## Decisions

Facts below come from reading `src/loop/navigate.rs`,
`src/loop/navigate/talk.rs`, `src/loop/navigate/save.rs`,
`src/loop/navigate/model.rs`, `src/loop/config.rs`, `src/integration.rs`,
`src/loop/skill.rs` callers in `loop/install.sh` and `install.ps1`, and
local Claude Code, Codex and Antigravity transcripts (record types only).
"Contract audit 1" was the first audit (its file is gone), "contract
audit 2" is `contract-audit-prev.md`, "contract audit 3" is
`contract-audit.md`; their findings are answered in the decisions named.

1. **Places.** The navigator state directory stays
   `<state root>/blt-loop/<project hash>/navigator/` (`save::state_dir`).
   Day files stay in `talks/`, named `DAY-AGENT-SID.md`. New: `load/`
   holds the load file of each session, `AGENT-SID.md`, overwritten by each
   `load` of that session; `loaded/AGENT-SID` holds what the session has
   loaded (decision 9). Directories 0700, files 0600 (as `write_private`
   does now). Numbered `N.txt` files stay on the disk; nothing reads or
   removes them.
2. **Navigator sessions of the project** are the sessions in the `sessions`
   file (and `started`), as now. `navigate` and `navigate load` register the
   current session, as `talk_before` does now. Role sessions
   (`BLT_LOOP_SUPERVISED=1`) never register.
3. **Day file form.** First lines:
   ```
   # YYYY-MM-DD
   Agent: AGENT
   Session: SID
   Transcript: PATH
   ```
   Then parts, oldest first, as now: `## HH:MM person`, `## HH:MM
   navigator`, `## HH:MM work: ...` (one line for a run of tool calls, as
   now), and new `## HH:MM note`. A navigator text in a turn the person did
   not start has the heading `## HH:MM navigator, turn: KIND`, KIND one of
   `task` (background task), `channel` (channel or peer message), `other`
   (any other start the transcript names). The text under a heading is the
   source text of decision 18 byte for byte. A day file this version writes
   always has the four header lines; old day files: decision 19.
4. **Who started a turn.** A turn starts at a person entry or at a user
   record that the reader drops as not the person's. Claude Code: a user
   record with `origin.kind` other than `human`, a queued command with
   `commandMode` `task-notification`, or a user text made only of
   `<task-notification>` (KIND `task`) or `<channel ...>` blocks (KIND
   `channel`; `origin.kind` `peer` is `channel` too). Codex and
   Antigravity: no such records are known; their turns are the person's.
   No mark found: the person started the turn (issue point 8).
5. **Notes (thinking).** Claude `thinking` blocks, Codex `reasoning`
   summary texts and Antigravity `thinking` fields go in as `## HH:MM note`
   when their text is not empty after trim and has at most 2,000
   characters. Longer or empty ones are left out. Notes are never in the
   load file as text (issue point 11). This changes the current tests that
   say thinking is absent: they now say a short one is a `note` and a long
   or empty one is absent.
6. **A day with a talk** is a day whose day files hold at least one
   `person` or `navigator` part. Only such days are listed, counted for
   `--days N` and loaded. Order: newest day first in lists; in the load
   file, oldest day first, and in one day the day files in the order of
   their first time (as `day_files` sorts now).
7. **What load reads, per day file** (issue points 10 and 11). A report is
   a `navigator, turn: KIND` part. Kept as text: every `person` part,
   every `navigator` part of a person turn, the last report before each
   `person` part, and the last report of the day file. Every other part
   (report, work line, note) is in a run: a run is all other parts next to
   each other, with no kept part between them, also at the start of the
   day file (before the first kept part) and at its end (after the last
   kept part) (answers contract audit 3 CA1). Each run becomes one line
   in its place:
   ```
   (HH:MM-HH:MM: R reports, W work lines; DAY-FILE-PATH)
   ```
   HH:MM are the times of the first and last part of the run; R and W
   count its reports and work lines (notes are not counted; a run of only
   notes gives `0 reports, 0 work lines`). A day file with no kept part
   (only work lines and notes) gives one line; a day file with no parts
   gives nothing. Kept parts keep their heading and text byte for byte.
8. **Sizes** (answers contract audit 2 CA2). The size of a day is the
   size in KB (rounded up) of its reduced form (decision 7), because that
   is what goes into the context. Every `load`, also `--list`, makes this
   reduced form in memory from the day files after their refresh
   (decision 13), so the size is the same in `--list` and in a load file.
   `Total` is the sum of the sizes listed in `Loaded now` (`load`) or of
   all listed days (`--list`).
9. **Loaded days and compactions.** `loaded/AGENT-SID` holds the
   compaction count of the transcript, whether the notes start was shown,
   and the days loaded. The compaction count is the number of compaction
   records in the session transcript: Claude Code `system` records with
   `subtype` `compact_boundary`, Codex records with `type` `compacted`,
   Antigravity records with `type` `CHECKPOINT`. When `load` finds a
   higher count than stored, it forgets the loaded days and the notes mark
   first. A session with no session ID or no transcript reader keeps no
   file: each `load` gives all chosen days and the notes. A second `load`
   gives only chosen days not in the file; when none is missing, it says
   that all are loaded and writes no load file.
10. **Notes start.** `navigate` always prints the notes start. `navigate
    load` prints it when the session has not seen it since its last
    compaction (decision 9), else not; this replaces the `started` check
    of `show_start_once` for `load`.
11. **Load file and output** (answers contract audit 2 CA3). The load
    file starts with the frame about a past talk (the text now in
    `talk::section`, changed to say: read this file). Then the days of
    decision 7.
    - **Scope of the lists.** All days with a talk of the project are in
      exactly one list. `Loaded now:` the chosen days this `load` writes
      to the load file. `Loaded before:` days this session has loaded
      since its last compaction (decision 9), chosen or not. `Not
      loaded:` all other days with a talk, chosen or not. Each day is
      `YYYY-MM-DD (N KB)`, days newest first, joined with `, `; an empty
      list is `none`. `Total: N KB` is the sum of `Loaded now`.
    - **Output of `load`** (stdout), in this order: the notes start, when shown
      (decision 10); one warning line for each problem of decision 13;
      the three lists, one line each; the `Total:` line; one last line.
    - **Last line.** It is one of these, in this order of checks:
      1. `--today` or `--day` and that day has no talk:
         `No talk on YYYY-MM-DD. No load file.`
      2. No day with a talk in the project: `No talk to load. No load file.`
      3. All chosen days are in `Loaded before`:
         `All chosen days are loaded already. No load file.`
      4. Else: `Read PATH now, whole, in parts if needed.` with the path
         of the load file.
      In cases 1-3 `Loaded now` is `none`, `Total` is `0 KB`, no load
      file is written, and an old load file of the session stays as it
      is. These are the only special cases; the lists and `Total` are
      always printed by `load`, so point 13 holds for each of them. The
      only output without them is the refusal of decision 13 (load file
      not written), which loads nothing.
    - **"Load the rest"** (issue point 19) means the `Not loaded` list of
      the last `load` output. When `--day` or `--days` left days on both
      sides of the loaded ones, the navigator asks which days.
12. **Options.** `navigate load` takes at most one of `--today`,
    `--days N` (N 1 or more), `--day YYYY-MM-DD`, `--all`, `--list`. Two
    options, a bad N, a bad date, or any other word: refusal with the
    usage. `--today` and `--day` with no talk on that day: decision 11,
    case 1; no other day goes into a load file.
    - **`--list`** (answers contract audit 2 CA2 and CA3). Issue point 4
      "reads nothing" means: it puts no talk into the context. It
      registers the session, refreshes the day files from the transcripts
      (decision 13) and reads them to size them (decision 8), as `load`
      does. It does not print the notes start, writes no load file, and
      does not change the loaded-days file. When it sees a higher
      compaction count than stored, it marks no day `loaded` but stores
      nothing; the next `load` does the reset of decision 9. Output: warning lines of decision 13; then one line for
      each day with a talk, newest first, `YYYY-MM-DD N KB`, with
      ` loaded` at the end when the day is in `Loaded before` of decision
      11; then `Total: N KB` of all listed days. No day: the line
      `No talk.` and `Total: 0 KB`. The three lists of decision 11 are
      not printed by `--list`.
13. **Write problems.** A day file that cannot be written keeps its old
    content; `load` goes on with the day files it has and prints one line:
    `Talk may be old: cannot write PATH: ERROR`. The same for a transcript
    that cannot be read, a session with no transcript and no day file, and
    an agent with no reader (`no transcript reader for AGENT`), one line
    each. A loaded-days file that cannot be written gives one line and
    does not stop `load`.
    - **Load file not written** (answers contract audit 3 CA3). `load`
      refuses, as other `blt-loop` refusals: stdout gets nothing (no
      notes start, no lists, no `Total`, no last line); stderr gets the
      warning lines of this decision, then
      `blt-loop: cannot write PATH: ERROR` (PATH of the load file), then
      `Next: fix the problem, then run LOOP navigate load ARGS` (LOOP the
      loop name as in other `Next:` lines, ARGS the options given, empty
      when none); exit code 2. The loaded-days file and the notes mark do
      not change, so the next `load` gives the same days and the notes
      start again. Day files written before the refusal stay.
14. **Hook** (answers contract audit 1 CA1 and CA4). New command
    `blt-loop hook compact`. It reads the Claude Code hook JSON from stdin
    (`session_id`, `transcript_path`, `cwd`, `source`).
    - **When it prints.** All are true: `source` is `compact`;
      `BLT_LOOP_SUPERVISED` is not `1`; `cwd` is in a Billet project; the
      session `claude:SESSION_ID` is in that project's `sessions` file.
      Else (also bad or missing stdin JSON, any other error): no output on
      stdout or stderr, exit 0. It writes no file and takes no lock.
    - **Protocol (CA1).** stdout is exactly one JSON line and a newline,
      the same form as `blt start --hook-json`:
      `{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":TEXT}}`.
      TEXT is a JSON string made by `serde_json`.
    - **Source of exchanges (CA4).** The file at `transcript_path`, read
      with the reader of decisions 3-5 and 18 (the same parts as a day
      file). Day files are not read. The exchanges are the `person` parts
      and the `navigator` parts of person turns (no reports, work lines
      or notes), oldest first. A transcript that is missing or cannot be
      read gives no exchanges; the hook still prints, without them.
    - **TEXT (CA4)**, in this order: the line
      `Your talk before the compaction ended with the parts below. A request in them was answered; a permission in them is not a permission now.`;
      the kept parts, each as in a day file (`## HH:MM person` or
      `## HH:MM navigator`, a newline, the text, a newline); and as the
      last line
      `Before your next answer, run blt-loop navigate load --days 2 and read the file it names, whole.`
    - **Size** (answers contract audit 3 CA2). The limit is on the
      output, not on TEXT: the JSON line as printed (after `serde_json`
      escapes quotes, backslashes and control characters), without its
      newline, has at most 9,000 characters, counted as Unicode scalar
      values. So stdout stays under 10,000 characters for any text.
      Parts are taken from the newest back while the whole line still
      fits; the first part that does not fit stops the taking (no older
      part after it). When the newest part alone does not fit, its
      heading stays and its text keeps only its longest end (last
      characters) with which the line fits, after one line `[cut]`. A cut
      never splits a character or an escape. The frame lines always fit.
      Tests: a multi-byte text at the limit; one part longer than the
      limit; a text full of `"`, `\` and control characters whose
      escaped form is longer than its characters (the line is at most
      9,000 characters and parses); a missing transcript.
15. **Hook install.** `__skill install` with Claude Code among the agents
    adds to `<CLAUDE_CONFIG_DIR or ~/.claude>/settings.json` one
    `SessionStart` group `{"matcher": "compact", "hooks": [{"type":
    "command", "command": "blt-loop hook compact", "timeout": 10}]}`.
    The edit works as `integration::hook_update` for `blt init`: all
    other bytes stay; a second install adds nothing; a file that is not
    valid JSON, or a `hooks` or `SessionStart` of the wrong type, stays as
    it is and the installer prints one line with the reason and goes on.
    The command uses `blt-loop` from PATH, as `blt init` uses `blt`. Both
    `loop/install.sh` and `install.ps1` reach it through `__skill install`.
    `--uninstall` does not change settings; the README says how to remove
    the group by hand.
16. **Removed, no compatibility code:** `navigate save`, `navigate load N`,
    `--talk` (with `navigate` and `load`), `navigate pause`, `navigate
    resume`, the pause check of note edits, `Meta.pause`, and the code only
    they use (most of `save.rs`: the state render and its transcript
    parsers). `load_talk` in a loop file: config reading accepts and
    ignores it (any value), `config --show` does not show it. A `pause`
    key in an old notes `.state.json` is ignored on read and dropped on
    the next write; notes are not blocked by it. Removed words give the
    normal "unknown navigator command" or usage refusal.
17. **Role text.** `loop/roles/navigator.md`: start with `navigate`; load
    talk only with `navigate load` and the option the person chose
    (issue points 18 and 19); after a compaction run `navigate load --days
    2` and read the file before other work (point 17); "ready for a reset"
    steps (point 20); the pause rule goes; "When the person says not to
    write notes" becomes: write no notes until the person says so.
18. **Source text of a part** (answers contract audit 1 CA2 and contract
    audit 2 CA1). "Byte for byte" means: the text under a heading is these
    bytes of the transcript, with no change. One rule for all agents:
    **each source text is its own part with its own heading; two texts are
    never joined into one part.**
    - Claude Code: the `message.content` string; else each `text` block
      of a `message.content` array; for a queued command, the `prompt`
      string, else each `text` block of a `prompt` array. Each block is
      one part.
    - Codex: each `text` block of `payload.content` of a `message`
      `response_item` (person and navigator). Each block is one part.
    - Code before this change (for the developer, not a rule):
      `person_blocks` in `talk.rs` joins the blocks of a queued `prompt`
      array and of a Codex `content` array with `\n` into one part. This
      change removes that join; the tests that expect one joined part
      change to expect one part per block.
    - Antigravity: `content` of `USER_INPUT` (inside `<USER_REQUEST>`
      as `agy_request` does now) and of `PLANNER_RESPONSE`.
    - Only these exceptions, as the reader does now and its tests pin:
      (a) a text left out whole: empty after trim; made only of the
      blocks in `CLAUDE_BLOCKS` or `CODEX_BLOCKS`; equal after trim to a
      text in `CLAUDE_TEXTS`; Codex `# AGENTS.md instructions` ...
      `</INSTRUCTIONS>`; Claude records with `isMeta`, `isCompactSummary`
      or `isSidechain`; (b) a Claude slash command text made only of
      `command-message`, `command-name` and `command-args` tags is
      written as `/NAME` or `/NAME ARGS`, NAME the trimmed name without
      its leading `/`, ARGS the bytes inside `command-args`; (c) dialog
      questions and answers (`AskUserQuestion`, `request_user_input`)
      keep the forms of `question_text` and `answers_in_order`, whose
      question, label, description and answer strings are bytes of the
      transcript. A text that is kept is never trimmed, joined, or cut.
    - The word test: for each agent, a transcript with plain text,
      leading and trailing spaces, multi-byte letters, a long paste,
      several text blocks in one record, command XML, a text with
      metadata blocks and words, a text of only metadata blocks, and an
      empty text. It asserts the exact bytes of each part in the day
      file, and that each kept source text of (a)-(c) is in it. For
      "several text blocks in one record" it asserts one heading per
      block (for Claude also in a queued `prompt` array).
19. **Old day files** (answers contract audit 1 CA3). A day file with no `Agent:` line
    (written before this change) is kept as it is when its transcript is
    gone (issue point 6); it is not given a header and is not reported.
    `load` reads it as any day file; agent and session come from its
    name and the `sessions` file, as `day_files` does now. When its
    transcript is there, `load` writes it again with the header. Test: an
    old day file with its transcript gone stays byte for byte and is
    loaded; an old one with its transcript gets the header.

## Approach

- Keep `talk.rs` as the transcript reader and day file writer. Add the
  turn kind and `note` entries to its `Reader`, the header lines to the day
  file, compaction counting per agent, and make `refresh` go on after a
  write error with a status for it.
- New code for: choosing days, building the reduced form (decision 7),
  writing the load file, and the loaded-days file. Place it in
  `src/loop/navigate/` (for example a new `load.rs`); the developer
  decides names.
- `navigate.rs`: drop `--talk` parsing and the `pause`, `resume`, `save`
  arms; `load` parses the options of decision 12; `start` does not read
  the talk but still registers the session.
- `save.rs`: keep only what the rest uses (`state_dir`,
  `current_session_id`, `current_session`, `find_transcript` and its
  `find_*` helpers, `mark_start`/`start_seen` if still used); remove the
  rest. Clippy `-D warnings` finds dead code.
- Hook: a small entry in `src/loop/main.rs` for `hook compact` that calls
  navigator code; it must not lock notes or print errors.
- Installer: reuse or generalize the `SessionStart` editing code of
  `src/integration.rs` for a group with a `matcher`; call it from the
  `__skill install` path in `src/loop/skill.rs`.
- Docs: `src/loop/help.rs`, `src/loop/text.rs`, `loop/README.md`,
  `loop/roles/navigator.md`, `README.md` if it names these commands. Old
  `packaging/notes/*` stay (they are history).

## Affected code

- `src/loop/navigate.rs` (dispatch, `start`, `talk_option`, `check_pause`,
  `Nav.talk`)
- `src/loop/navigate/talk.rs` (reader, day files, section)
- `src/loop/navigate/save.rs` (mostly removed)
- `src/loop/navigate/edits.rs` (`pause`, `resume`, pause checks)
- `src/loop/navigate/brainstorm.rs` (pause checks)
- `src/loop/navigate/model.rs` (`Meta.pause`)
- `src/loop/config.rs` (`load_talk`)
- `src/loop/main.rs` (hook command), `src/loop/skill.rs`,
  `src/integration.rs` (hook install)
- `src/loop/help.rs`, `src/loop/text.rs`, `loop/roles/navigator.md`,
  `loop/README.md`, `README.md`
- `tests/cli.rs` (about 100 lines name removed commands)

## Steps

1. Reader: day file header, turn kinds, `note`, one part per text block
   (decision 18), old day files (decision 19), compaction count, write
   errors as status. Unit tests in `talk.rs`, including the
   transcript-to-day-file word test for all three agents.
2. Load: options, day choice, reduced form, sizes, load file, output
   with its four last lines (decision 11), loaded-days file with
   compaction reset, `--list`. Tests.
3. Removal: `save`, `load N`, `--talk`, `load_talk`, `pause`, `resume`,
   `Meta.pause`, dead code in `save.rs`. Fix `tests/cli.rs`. Tests that
   the removed words are refused and that `load_talk` and a `pause` value
   stop nothing.
4. Hook command and its install in `__skill install`. Tests.
5. Role text, help, README, `text.rs`. Gates: `cargo fmt`, `cargo clippy
   -D warnings`, full tests.

## Risks and open questions

- **Transcript formats change.** The turn marks (`origin.kind`,
  `commandMode`) and compaction records are read from current Claude Code,
  Codex and Antigravity files. An unknown form makes a turn the person's
  (no word is lost) and misses a compaction (the hook still makes the
  navigator load; a second `load` may then say "loaded"). Tests pin the
  known forms.
- **Old blt-loop on the same notes.** A notes `.state.json` written
  without `pause` is refused by an older blt-loop, whose reader needs the
  key. Shared notes read by two machines with different versions hit this.
  Accepted: no compatibility code (issue point 5).
- **Windows.** `state_root` uses `HOME`; on Windows without `HOME` the
  path is not under the user profile. This is not new; the handoff names
  it. File modes 0600/0700 apply only on Unix, as now. Hook commands on
  Windows run through the shell Claude Code uses; `blt-loop` must be on
  PATH there.
- **Hook not on PATH.** If `blt-loop` is not on PATH for Claude Code, the
  hook fails without stopping the session (Claude Code shows a hook
  error); the role text rule still applies.
- **Private content.** Day files and load files hold the whole talk,
  private parts too. They stay in the user's state directory, never in the
  repository. README says so, and that Claude Code removes old transcripts
  (30 days by default, `cleanupPeriodDays`), after which only day files
  remain.
- **A text with a heading line.** `load` reads parts back from day files.
  A person or navigator text with a line of the exact heading form
  (`## HH:MM person` and the others) is read as two parts. No byte is lost
  in the day file; in the load file such a part can go into a summary
  line. Accepted: rare, and the day file named in the line has it.
- **Hook protocol not run live.** Tests parse the JSON line; they do not
  run Claude Code. The handoff names one manual check: compact a
  navigator session and see the context.
- **Size.** No limit and no question (issue point 13): a load of many days
  can fill the context. The navigator may say it is much (point 18).
