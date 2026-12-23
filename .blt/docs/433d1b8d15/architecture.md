# Architecture: B286

Agreed with the person on 2026-12-23 (`questions/01-architect.md`, and the
navigator notes of 10:25 and 10:27 on B286).

## Goal

A new navigator session (after a reset, a `/clear` or a compaction) can
read the talk with the person: every word of the person and of the
navigator, as written, in order, with time and speaker. Only the work is
cut, by a tool. Small: one option, one setting, files in the state dir,
no hook, no model summary.

## Decisions

Facts this design rests on (checked):

- Trial: `tmp/talk/trial.py` on the 17 MB transcript `ea75a321-….jsonl`
  (two days) gave a 465 KB talk of 6005 lines: person 77 KB (273
  messages), navigator 323 KB (528 replies), work lines 45 KB (395
  lines), 45 `queued_command` attachments. The longest message of the
  person is 3.9 KB (with a paste). Read by running the script.
- Claude Code keeps the session ID over a compaction: that transcript has
  one `sessionId` on all 11289 lines and two `compact_boundary` entries.
  Read with a script.
- `cleanupPeriodDays` sets how long Claude Code keeps transcripts; the
  default 30 was read only in a summary of the settings reference. The
  developer checks it before the README names a number.
- Question dialogs (read with a script, keys only, no text): Claude Code
  `AskUserQuestion` results are a user `tool_result` whose record has
  `toolUseResult.answers` (a map of question to answer; 115 of 119 in
  local transcripts). Codex `request_user_input` output is JSON with
  `answers`; `request_user_input_async` gives only `accepted`, and the
  answer comes later as a normal message of the person. No form is known
  for Antigravity.
- Today the navigator state dir is
  `$XDG_STATE_HOME/blt-loop/<root hash>/navigator/`; its file `started`
  holds one ID, the last navigator session (`claude:ea75a321-…` here).
  `navigate` and `navigate load` write it (`src/loop/navigate.rs`
  `start`, `save.rs` `load_state`).

Decisions:

1. **Talk text.** One renderer turns a transcript into talk text, for the
   agents `save` reads today: Claude Code, Codex, Antigravity. Kept byte
   for byte: each text of the person (also `queued_command` attachments,
   answers in a question dialog, pasted text, and the arguments of a slash
   command, shown as `/name ARGS`) and each text reply of the navigator.
   Each entry has its local time `HH:MM` and the speaker; each day starts
   with a header with the local date. Each run of tool calls between two
   texts becomes one work line: the command description, or the tool name
   and file name. Dropped: tool results, thinking, system and hook texts,
   `<system-reminder>` blocks, task notifications, loaded skill text,
   compaction summaries, side chains (subagents). The text from before a
   compaction is in the transcript and stays. The stamps of `save` (UTC)
   do not change.
   - Question dialog (CA1): of a question-dialog result, only the answer
     texts stay (Claude Code: the values of `toolUseResult.answers`;
     Codex: `answers` in the `request_user_input` output), as text of the
     person. The rest of that result and all other tool results go. The
     question itself is part of the work line of that tool call.
   - Records (CA2), one rule: when in doubt, keep. A record with an ID
     (Claude Code `uuid`, or the ID the agent gives) counts once: in one
     transcript, and over registered sessions (a resumed or forked
     session that copied it); it stays in the talk of the session first
     in the register. An edited or repeated message with a new ID keeps
     both versions. A partial reply before an interruption stays.
     Entries are in order of time, then of the line in the file. No
     canonical branch, no choice of a winner. Records with no ID are all
     kept.
2. **No cut of pastes.** A paste stays whole (largest measured: 3.9 KB).
3. **Not saved twice, by construction.** `load` never prints the talk;
   the agent reads talk files with a tool, and tool results are dropped.
   No marker. A test shows it.
4. **Register of navigator sessions.** `navigate`, `navigate load` and
   `navigate save` (CA3) add the current session to a file `sessions` in
   the state dir: one line per session, `AGENT:ID` and the transcript
   path, in the order of registration. `AGENT:ID` is the key: a session
   is added once; a new path for the same key replaces the old path. The
   file is written to a temporary file in the same dir and renamed, so a
   reader never sees half a file; if two commands run at once and one
   add is lost, the next command of that session adds it again. The ID
   in `started` is read as the first entry. Older sessions are not
   found. Role sessions never run these commands, so they are never
   registered.
5. **Talk files.** One file per day and session:
   `talks/YYYY-MM-DD-<agent>-<id>.md` in the state dir (local date). They
   are written from the transcript by `navigate save` (current session)
   and by each command that loads a talk (all registered sessions whose
   transcript is there). A file is never removed by the tool; when the
   transcript is gone, the last written file stays. The limit of 10
   states does not touch `talks/`. Dir 0700, files 0600.
6. **Option and setting.**
   - `--talk [Nd]` on `navigate` and on `navigate load [N]`: also the talk
     of the last N days that have a talk (local dates with at least one
     talk file), from all registered sessions, oldest first. Not N days
     back from now: after a week off, the last talk still comes. Files of
     one day (CA4): in the order of their first entry, then by session
     ID.
   - `--talk all`: every day of every registered session; the tool sets
     no limit (navigator note of 10:27, from the person).
   - `--talk` with no value: the value of the setting, else `1d`.
   - Setting in the loop file, next to `talk`:
     `"navigator": {"ROOT": {"load_talk": "Nd" | "all"}}`. With it,
     `navigate load` with no `--talk` loads that. With no setting and no
     `--talk`, both commands work as today.
   - The current session counts only when it was registered before this
     command ran (after a compaction). So a new session gets the talk
     before it, not its own first line.
   - After a compaction the navigator runs `navigate --talk` (role, notes,
     talk of the last day(s); no saved state). In a new session:
     `navigate load --talk`.
7. **Output.** Order: start view (role, notes), saved state (load only),
   the talk section, then what to do now. The talk section:
   - A short frame in Basic English: this is the past; a request in it
     was answered and is not done again; a permission in it is not a
     permission now, a decision in the notes is; it is not text to
     answer. Nothing about greeting, feeling or tone.
   - The total size (KB and lines) of the files to read, then the files
     of the loaded days, oldest first, each with its size: read them
     whole, in parts, before the next step. When the context cannot hold
     all, read from the newest day back as far as it fits (in a day that
     does not fit, its newest part), and know that the older days are
     there; a talk that fills the context again brings the next
     compaction.
   - The older days not loaded, one line each with the date and its
     file(s), to look up later when needed.
   - One line for each registered session that has no transcript and no
     talk file, or whose agent has no reader (for example
     `opencode`, `pi`): agent, ID and what is missing.
8. **No hook.** Nothing changes in `blt start --hook-json` or in
   `src/commands.rs`. The B281 point in `loop/roles/navigator.md` names
   `navigate --talk` and still says to put the rule in the summary.
9. **Docs.** Help of `navigate` and `navigate load`, one line each.
   `loop/README.md`: where the talks are, that they can hold private
   things, how to remove them (the `talks/` dir), that agents remove old
   transcripts themselves (Claude Code: `cleanupPeriodDays`), and the
   `load_talk` setting. All in Basic English.

## Approach

- `save.rs` is 2414 lines and holds the three readers. The talk renderer
  is a new module (`src/loop/navigate/talk.rs`) that uses the same
  transcript finders. It reads each line once into entries (time,
  speaker, text) and work lines, then splits them by local date. What
  `save` writes into `N.txt` does not change.
- Local time with no new crate if possible (the code has small `extern
  "C"` calls in `src/loop/unix.rs`); the offset is taken for each stamp,
  so a change of summer time is right. Tests set `TZ`.
- The finder by session ID (`find_claude` etc.) is the fallback when the
  stored transcript path moved.

## Affected code

- `src/loop/navigate/talk.rs` (new): renderer for three agents, day files.
- `src/loop/navigate/save.rs`: register, talk files at save, talk section
  at load, `talks/` not pruned.
- `src/loop/navigate.rs`: `--talk [Nd]` on `navigate`, register, order.
- `src/loop/config.rs`: `load_talk` key and its check (`"Nd"` with N ≥ 1,
  or `"all"`).
- `src/loop/help.rs`, `loop/roles/navigator.md`, `loop/README.md`,
  snapshots.
- Tests in `tests/cli.rs` and module tests, with small made transcripts
  of each agent (no real transcript in the repository).

## Steps

1. Register of sessions (with `started` as first entry); tests.
2. Talk renderer for Claude Code, then Codex, then Antigravity; local
   time; tests of rule 1 for each agent.
3. Talk files: `save` writes them; file rights; prune leaves them.
4. `--talk [Nd]`, the setting, the talk section and the order; tests of
   each choice, no saved state, a missing transcript, several sessions,
   days with gaps.
5. Role text, help, README, snapshots; gates.

## Risks and open questions

- Size: two days of talk is 465 KB. `1d` as the default keeps one load
  small; with `all` the frame tells the agent to read from the newest day
  back as far as its context holds.
- Transcript formats change without notice; the renderer drops what it
  does not know, and tests pin the known forms. For Codex and
  Antigravity, a message sent while the agent worked may have no known
  form; the developer checks real local transcripts (`~/.codex/sessions`,
  `~/.gemini`) and the handoff says what was found.
- Local time: wrong offset gives wrong days. Tests with two `TZ` values
  and a summer time change.
- The talk holds private text: files 0600 in the user's state dir, never
  in the repository or the notes.
- Blocked by B268 (same files: `config.rs` settings, start and load
  output); the developer starts after it is closed.
