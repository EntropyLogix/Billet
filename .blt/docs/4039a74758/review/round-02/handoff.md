# Handoff: B295, round 02

## Summary

Fixes gate-1 to gate-4 of round 01 and N4 of the navigator trial.
`navigate` now marks the notes start as seen for the session, so a later
`navigate load` gives only the lists. The brainstorm role names no pause.
A test keeps the last report of a day file. Hook tests use the literal
9,000. The load file names each day file once (`Day file: PATH`); a summary
line holds only times and counts, with no count of 0.

Part of this work was in the worktree from an earlier round-02 session that
ended with exit 1 (08:05-08:07 UTC, `sessions.jsonl`): `mark_notes_seen`,
the brainstorm role and role-file test, the last-report test, and the
`Day file:` line in `reduced`. This session checked each with a mutant,
did the rest, and fixed the tests it broke.

## Changes

- `src/loop/navigate/load.rs`: `Nav::mark_notes_seen` writes `notes shown`
  in `loaded/AGENT-SID` (with the reset on a higher compaction count, as
  `load`); the frame text says the left out parts are in the file of the
  `Day file:` line above.
- `src/loop/navigate.rs:2247`: `start` calls `mark_notes_seen`.
- `src/loop/navigate/talk.rs` `reduced`: first line `Day file: PATH`;
  summary line `(HH:MM-HH:MM: R reports, W work lines)`, a count of 0 left
  out, `(HH:MM-HH:MM)` when both are 0; new test
  `reduced_form_keeps_the_last_report_after_the_last_person_part`.
- `loop/roles/brainstorm.md`: step about `Paused:` and `navigate resume`
  removed, steps renumbered; start snapshot updated.
- `src/loop/navigate/hook.rs` tests: own `const MAX: usize = 9_000`, not the
  product `LIMIT`.
- `tests/cli.rs`: `hook_context` checks the line without its newline against
  9,000; the hook CLI test has a transcript with one 20,000-character text
  and asserts a line of exactly 9,000; role-file test checks all
  `loop/roles/*.md` for `Paused:` and removed commands; new test
  `loop_navigator_load_after_navigate_gives_no_second_notes_start`; load
  tests expect the `Day file:` line; the role session test asserts only
  `loaded/claude-s1` (written by `navigate` of the navigator session), not
  an empty `loaded`.
- `loop/README.md`: summary line example without `; PATH`, count of 0 left
  out, `Day file: PATH` at the start of each day file part.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| gate-1 no second notes start | `tests/cli.rs:59230`: `navigate` then `load` in session `s1`: output has no `Role:`, no `--- talk ---`, is exactly `Loaded now: ...`, `Loaded before: none`, `Not loaded: none`, `Total: 1 KB`, `Read ...`; after a `compact_boundary` record `load` prints the notes start again. Mutant: line `self.mark_notes_seen();` removed from `src/loop/navigate.rs:2247` -> `cargo test -q --test cli loop_navigator_load_after_navigate` FAILED, panicked at `tests/cli.rs:59243` (`!out.contains("Role:")`). |
| gate-1 role session | `tests/cli.rs:59744`: role session `role1` (`BLT_LOOP_SUPERVISED=1`) runs `navigate`, `load`, `load --list`; `loaded/` holds only `claude-s1`. |
| gate-2 brainstorm role | `git diff main -- loop/roles/brainstorm.md`: step 4 removed, old step 5 is 4. `tests/cli.rs:57457` checks every `loop/roles/*.md` for `Paused:`, `navigate save`, `--talk`, `navigate pause`, `navigate resume`. Mutant: line with `` `Paused:` `` added to `brainstorm.md` -> `loop_navigator_role_text_and_docs` FAILED (`Paused: in .../brainstorm.md`). Start snapshot passes in the full run. |
| gate-3 last report of a day file | `src/loop/navigate/talk.rs:2708`: person, answer, reports and work lines, last report, a work line, no later person part; expected `(02:00-02:30: 1 reports, 1 work lines)`, `## 03:00 navigator, turn: task\nreport two`, `(03:01-03:01: 1 work lines)`. Mutant: final `if let Some(report) = last_report { kept[report] = true; }` removed -> `cargo test -q --bin blt-loop reduced_form` FAILED, panicked at `talk.rs:2714`. |
| gate-4 limit 9,000 | `hook.rs:180` test `MAX = 9_000`; `hook.rs:226`, `:248`, `:263`; `tests/cli.rs:59960` (`assert_eq!(..., 9_000)` on a real hook run). Mutant: `const LIMIT: usize = 9_001;` -> `cargo test -q --bin blt-loop hook::tests` FAILED 3 of 5 (`hook.rs:194`, `:254`); `cargo test -q --test cli loop_hook_compact` FAILED at `tests/cli.rs:59960` (left 9001, right 9000). With 9,000 both pass. |
| N4 day file named once, no count of 0 | `talk.rs:2655` (`Day file: /t/day.md` first, `(01:00-01:01: 1 work lines)`, `(01:00-01:05)` with no counts), `talk.rs:2708`; `tests/cli.rs:59039` (load file `# DAY\nDay file: PATH\nAgent: ...`), `:59457`, `:59626`. These assert exact text, so the old form `; PATH` in a line or no `Day file:` line fails them. README `loop/README.md:1076-1080`. |
| N4 frame text | `src/loop/navigate/load.rs:39` and `tests/cli.rs` `LOAD_FRAME` (asserted on the load file start, `tests/cli.rs:59162`). |
| Round 01 items | not changed in this round except where named above; the full suite passes. |
| Manual check in Claude Code | not verified here; steps as in the round-01 handoff. |
| Linux, macOS, Windows | Linux only, as in round 01. |

## Contract notes

- CA1 (runs at both ends summarized): done. `talk.rs:2655` (run before the first and after the last kept part, one line each) and `talk.rs:2708`.
- CA2 (hook limit on the escaped JSON line): done. `hook.rs:263` (`"`, `\`, control characters, line parses, at most 9,000) and gate-4 above.
- CA3 (load file write error: stderr refusal with `Next:`, no lists): done. `tests/cli.rs` `loop_navigator_load_file_write_error_refuses_and_keeps_loaded_days` passes in the full run.

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -- -D warnings`: exit 0.
- `cargo test -q`: exit 0 (lib 14, blt-loop unit 172, cli 1061 + 1 ignored, loop_prompts 23). The first full run in this session failed 3 load tests on the old form (no `Day file:` line, empty `loaded/`); fixed as above.

## Disputed

- Items of the round-01 handoff `Disputed` stay as they are (accepted by the gate).

## Unrelated problems recorded

- none.

Worktree: /config/workspace/Billet-b295
Branch: b295-load-the-navigator-s-talk-with-one-simple-command
Fingerprint: HEAD a99d0fe869f02551832de00916aaf73adfeb9418 diff 60a349961657 untracked e69de29bb2d1
