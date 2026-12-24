# Handoff: B295, round 01

## Summary

`navigate load` now writes the day files again, reduces the talk of the
chosen days, puts it in one load file per session, and prints the lists of
days. `navigate` gives the notes only. `save`, numbered states, `load N`,
`--talk`, `load_talk`, `pause` and `resume` are gone. Claude Code gets a
`SessionStart` hook `blt-loop hook compact`; the installer adds it.
N1, N2 and N3 of `navigator-points.md` are done.

## Changes

- `src/loop/navigate/talk.rs`: day files with a header (`Agent:`,
  `Session:`, `Transcript:`); one part per text block; turn kinds
  (`task`, `channel`, `other`), queued commands start no turn (N1);
  `note` parts; `, lines: N` on a heading when the text has a line in heading
  form (N3); parse of day files; reduced form (decision 7); compaction count;
  write errors do not stop the refresh.
- `src/loop/navigate/load.rs` (new): options, lists, `Total`, the four last
  lines, the load file `load/AGENT-SID.md`, the loaded days
  `loaded/AGENT-SID`, compaction reset, refusal on a load file write error.
- `src/loop/navigate/hook.rs` (new): `blt-loop hook compact`, JSON line at
  most 9,000 characters, cut rule, project found by `CLAUDE_PROJECT_DIR`,
  `cwd` of the hook, then `cwd` values in the transcript (N2).
- `src/loop/navigate/transcripts.rs` (new): transcript finding, moved from
  `save.rs`; `save.rs` removed.
- `src/loop/navigate.rs`, `model.rs`, `edits.rs`, `brainstorm.rs`,
  `commit.rs`, `config.rs`: removed save, states, `load N`, `--talk`, pause,
  resume, the pause check and the `load_talk` check; an old `pause` key is
  read and dropped; `load_talk` is accepted with any value and not shown.
- `src/integration.rs`, `src/lib.rs`, `src/loop/skill.rs`: one hook group
  writer for `blt init` and the `blt-loop` installer (`HookSpec`,
  `session_start_update`); the installer adds the compact hook.
- `src/loop/main.rs`, `help.rs`, `text.rs`: `hook compact` route and usage;
  help without removed commands.
- `loop/roles/navigator.md`, `loop/README.md`: load, list, day files, private
  data, transcript removal, hook, install and removing by hand.
- `tests/cli.rs`, unit tests, `tests/snapshots/` (usage and navigator role
  text, only the changed lines).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1 `navigate` notes only | `tests/cli.rs:59017` asserts the start output has no talk part and no load file; snapshot `tests/snapshots/loop/navigate/start/expected.json` |
| 2 `load` notes + all days | `tests/cli.rs:59017` first `load`: notes start, `--- talk ---`, lists, `Read PATH now, whole, in parts if needed.`, file text `LOAD_FRAME` + 3 days oldest first |
| 3 only days with talk, newest first; `--days`, `--today`/`--day` with no talk | `tests/cli.rs:59017` (`--days 1`, `--day 2026-12-16`, `No talk on 2026-12-14. No load file.`), `tests/cli.rs:59622` (local time zone days) |
| 4 `--list` loads nothing | `tests/cli.rs:59258`: sizes, ` loaded`, `Total`, no load file, loaded days not changed, new size after a changed transcript |
| 5 removed commands; old files and `load_talk` stop nothing | `tests/cli.rs:59710` (`save`, `load 3`, `--talk`, `pause`, `resume` refused with usage; `load_talk` and `pause` in `.state.json` stop no command; old state files stay); `src/loop/config.rs:2571` |
| 6 day files written again; gone transcript keeps files | `tests/cli.rs:59389` |
| 7 header lines | `src/loop/navigate/talk.rs:2723` |
| 8 turn kinds, notes, bytes | `talk.rs:2515` (kinds), `talk.rs:2331`, `:2401`, `:2482` (bytes, notes), `tests/cli.rs:59479` |
| 9 day file write error | `talk.rs:2741` (old file stays, other session written, one error line; fails if the error is not seen), `tests/cli.rs:59353` (`Talk may be old: cannot write ...`, load goes on) |
| 10, 11 reduced form | `talk.rs:2645` (kept parts, runs at both ends, notes not counted, a night of 40 reports gives one line and the last report, empty and quiet files) |
| 12 one file, frame, read instruction | `tests/cli.rs:59017` (`LOAD_FRAME`, last line) |
| 13 lists always, sizes, `Total` | `tests/cli.rs:59017`, `:59208` (all four last lines with lists and `Total`) |
| 14 loaded days, second load only missing | `tests/cli.rs:59017` (`All chosen days are loaded already. No load file.`, missing days only), `:59258` (compaction record gives days and notes again) |
| 15 hook | `tests/cli.rs:59821` (navigator session, role session, no navigator session, not `compact`, bad JSON, gone transcript, cwd outside the project), `hook.rs:205-261` |
| 16 installer | `tests/cli.rs:39197` (added once, other bytes stay, invalid JSON stays with one line, `--uninstall` keeps settings) |
| 17 other agents | `loop/roles/navigator.md`; `tests/cli.rs:57457` needle of the compaction rule |
| 18, 19, 20 role text | `tests/cli.rs:57457` needles for "The person decides", "Load the rest", "ready for a reset" |
| Places [1], modes | `tests/cli.rs:59017` (`mode_of` 0700/0600 on `talks`, `load`, `loaded` and files) |
| Sessions [2] | `tests/cli.rs:59674` (role session not registered, nothing kept) |
| Day file [3], turn start [4], note [5] | `talk.rs:2515`, `:2723`, `:2331` |
| Day with talk [6], order | `tests/cli.rs:59017` (lists newest first, file oldest first), `talk.rs:2645` (quiet file) |
| Report [7] | `talk.rs:2645` |
| Size [8] | `tests/cli.rs:59258` (same size in `--list` and `load`) |
| Compaction [9] | `talk.rs:2689` (all three agents), `tests/cli.rs:59258` |
| Notes start [10] | `tests/cli.rs:59017` (second load no notes), brainstorm load test |
| Output [11] | `tests/cli.rs:59017`, `:59208` |
| Options [12] | `tests/cli.rs:59208` (bad options refused with usage), `:59258` |
| Problems [13] | `tests/cli.rs:59317` (stdout empty, stderr warning lines + `blt-loop: cannot write ...` + `Next: ...`, exit 2, loaded days kept), `:59353`, `:59389` (no transcript and no day file named), `talk.rs:2274` (no reader) |
| Hook [14] | `tests/cli.rs:59821`, `hook.rs:224` (multi-byte at the limit), `:246` (one part over the limit, `[cut]`), `:261` (`"`, `\`, control characters; line parses and is at most 9,000), `:205` (no transcript) |
| Install [15] | `tests/cli.rs:39197` |
| Words [18] | `talk.rs:2331` (Claude: plain, spaces at ends, multi-byte, long paste, several blocks also in a queued `prompt`, command XML, metadata with words, only metadata, empty), `:2401` (Codex), `:2482` (Antigravity) |
| Old day files [19] | `tests/cli.rs:59389` (no header, transcript gone: byte for byte, loaded, not reported) |
| Removed [16] | `tests/cli.rs:59710`, `config.rs:2571`, `tests/snapshots/loop/navigate/start/expected.json` call 6 (`pause` dropped from `.state.json`) |
| Codex and Antigravity load | `tests/cli.rs:59559` |
| README, help, role agree; no removed command | `tests/cli.rs:57457`, `:13590`, `:32834`; `loop_prompts` snapshot `all_prompt_sources_have_snapshot_output` |
| N1 queued notice in a person turn | `tests/cli.rs:59479` (person, tool call, queued `task-notification`, answer: answer is in the load file as `navigator`), `talk.rs:2515` |
| N2 cwd outside project | `tests/cli.rs:59821` (`CLAUDE_PROJECT_DIR` set, cwd outside: text; no variable, cwd outside: transcript `cwd` used); last line names the project dir |
| N3 heading-form line in person text | `talk.rs:2617` (`## 05:59 work: x` in person text stays in its part, heading `, lines: N`), `talk.rs:2645` (reduced form keeps it whole) |
| Fails without the change | the commands, files and hook did not exist before; each test above calls them. `talk.rs:2741` was vacuous at first (permissions were reset); it now blocks the temp file and asserts one error. |
| Manual check in Claude Code | not verified here. Steps: run `blt-loop __skill install` for Claude Code, start a session, run `blt-loop navigate`, talk a few turns, run `/compact`; the context after it must show the last exchanges and `Before your next answer, run cd PROJECT && blt-loop navigate load --days 2 ...`. In a role session (`BLT_LOOP_SUPERVISED=1`) `/compact` must add nothing. |
| Linux, macOS, Windows | Run on Linux only. File modes are set only on Unix (`cfg(unix)`); on Windows the files have default rights. The state root and the hook command (`blt-loop` on PATH) are as for `blt init`. Most CLI tests are `cfg(unix)`. macOS and Windows not verified. |

## Contract notes

- CA1 (runs at both ends summarized): done. `talk.rs:2645` asserts the run before the first kept part and after the last kept part each give one line.
- CA2 (hook limit on the escaped JSON line, at most 9,000): done. `hook.rs:224`, `:246`, `:261` count the escaped line with its JSON form and parse it.
- CA3 (load file write error: stderr refusal with `Next:`, no lists): done. `tests/cli.rs:59317`.

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -- -D warnings`: exit 0.
- `cargo test`: exit 0 (lib 14, blt-loop unit 171, cli 1060 + 1 ignored, loop_prompts 23).
- In the first full run 4 `loop_engine_*` tests failed with `Text file busy` (ETXTBSY) at `tests/cli.rs:87601` (`replace_program_by_rename`, from commit 72b5a3a). They passed alone and in the next two full runs.

## Disputed

- Hook last line: the contract gives `Before your next answer, run blt-loop navigate load --days 2 and read the file it names, whole.` N2 asks that it names the project dir, so it is `Before your next answer, run cd 'PROJECT' && blt-loop navigate load --days 2 and read the file it names, whole.`
- Heading `## HH:MM KIND, lines: N` (N lines of text) is added only when a text has a line in heading form. It is not in [3]; it is how N3 is kept when a day file is read again.
- `load` prints `--- talk ---` after the notes start, as `navigate` prints `--- instructions ---`. Not in [11].
- A session with no ID writes `load/unknown.md`.
- `hook compact --help` prints a usage, so help tests know the command.
- In `loop/README.md` the compaction rule shows `navigate load --days 2` without `blt-loop `, because the docs test takes each `blt-loop ...` code as a usage form.

## Unrelated problems recorded

- The ETXTBSY failure above was seen once; not recorded as an issue.

Worktree: /config/workspace/Billet-b295
Branch: b295-load-the-navigator-s-talk-with-one-simple-command
Fingerprint: HEAD a99d0fe869f02551832de00916aaf73adfeb9418 diff ad21d5730000 untracked e69de29bb2d1
