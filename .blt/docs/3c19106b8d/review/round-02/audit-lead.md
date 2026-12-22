# Audit: B274, round 02 (lead)

## Verdict

accepted

## Code state

`Code:` line of `blt-loop audit B274`: matches the handoff (HEAD ea660dde884c, diff 9ca33e0df340, untracked e69de29bb2d1). Diff read as `git diff` against HEAD in /config/workspace/Billet-b274 (all changes are not committed): `src/loop/answer.rs`, `src/loop/engine.rs`, `src/text.rs`, `tests/cli.rs`. `main` moved to bb6f641 after ea660dd: `git diff --stat ea660dd main -- src tests` shows only `src/loop/usage.rs`, no file of this work.

## Findings

None.

## Verified claims

- Gates (command run in the worktree): `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets -- -D warnings` exit 0; `cargo test --locked` exit 0 (cli 977 passed, 1 ignored; loop_prompts 23 passed; other suites pass).
- D1 of round 01, one line with the cause: done. Code read: `src/loop/engine.rs:1873-1880` takes the first non-empty stderr line of `blt note` and drops `blt: `; `src/loop/answer.rs:291-297` trims final periods and adds one. Test `loop_answer_gives_the_cause_when_the_note_is_refused_for_another_reason` (`tests/cli.rs`) asserts the full stderr (`assert_eq!`), and `blt show` and `status` equal before and after; it passes.
- D1 case group (other `blt note` errors on the same path): checked by a probe. In a copy of the worktree, a fake `blt` first on PATH fails `note` with given stderr; then the real `blt` is put back and the same answer is accepted. Results, each with `Next: blt-loop status ID`, `blt show` and `status` unchanged:
  - empty stderr: `could not write the note for ID: blt note failed.`
  - `blt: registry is locked.` then a `Usage:` line: `...: registry is locked.` (one period, no `Usage:`)
  - blank lines, then `error: disk full`: `...: error: disk full.`
- Spawn failure of `blt` (not on PATH): not used here, because `issue::command` gives `blt not on PATH` through the same `refuse` (code read, `src/loop/issue.rs:71-77`); the path is the same as the probed ones.
- D2 of round 01, room per stop kind and in characters: done. Tests `loop_answer_room_follows_the_text_before_the_reason` (prepare: 403 refused with `takes at most 402.`, 402 accepted and shown) and `loop_answer_counts_the_reason_in_characters` (478 `é` refused with `takes at most 477.`, 477 accepted and shown); both pass. Other stop kinds (`auditors`, `contract audit limit`) use the same formula `NOTE_MAX - (note length - reason length)` (code read, `src/loop/answer.rs:280-289`).
- Reason at the maximum / one over: `loop_answer_takes_a_reason_up_to_the_room_left_in_the_note` (477 accepted, note shown) and `loop_answer_says_how_long_a_reason_may_be_and_changes_nothing` (478 refused, show and status unchanged, 477 then accepted); both pass.
- A refused answer changes nothing: both refusals return before `write_answer` and `clear_stop` (code read, `src/loop/answer.rs:280-297`); tests and probes compare `blt show` and `status`.
- Count matches `blt note`: `blt` counts the untrimmed note in characters (`src/text.rs:77`, `NOTE_MAX`), and the loop counts the same string the same way.
- Mutants (copy of the worktree, `cargo test --locked --test cli loop_answer_`), each caught:
  - room fixed to `NOTE_MAX - 23`: `loop_answer_room_follows_the_text_before_the_reason` FAILED.
  - lengths in bytes (`len()`): `loop_answer_counts_the_reason_in_characters` FAILED.
  - check dropped (limit + 1000): 3 tests FAILED.
  - `>=` for `>` (off by one): 4 tests FAILED.
- No mutants for D1: it is about message text, and the full-stderr test plus the probes check it.
- Text in Basic English (AGENTS.md): the new messages `the reason has N characters; this answer takes at most M.` and `could not write the note for ID: CAUSE.` are short and have one meaning. No code comments added.

## Not verified

None.
