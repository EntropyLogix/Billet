# Handoff: B295, round 04

## Summary

Fixed gate-1 to gate-3 of the round-03 decision. A Claude `queued_command` now uses the notice rules: a prompt of only `<channel ...>` or only `<task-notification>` blocks gives no part, and a queued notice (also `commandMode: "task-notification"`) starts a turn only when no turn runs (start of the transcript, or after a `turn_duration` record); in a running turn it changes nothing (N1). An old day file with no `Agent:` line and a heading-form line is written again with the header and only the transcript's parts. A new test pins that old numbered state files stay and are not read. Gates pass.

## Changes

- `src/loop/navigate/talk.rs:66` `Reader.running`: true after a person record or a turn start, false at the start and after a Claude `system` record with `subtype: "turn_duration"` (`talk.rs:659`, `Reader::end_turn` at `talk.rs:127`). `Reader::queued_notice` (`talk.rs:121`) starts the turn only when `running` is false. In doubt (no `turn_duration`) the turn stays as it is, as the navigator note of 09:28 says.
- `talk.rs:618` `queued_notice_turn`: `commandMode: "task-notification"` is `task`; a prompt whose blocks are all text and all `<task-notification>` or `<channel ...>` blocks is a notice of that kind. The `attachment` branch (`talk.rs:640-658`) sends notices to `queued_notice`; other queued commands end a background turn as before (lead-1) and give person parts, leaving out notice blocks.
- `talk.rs:1025` `with_old_words`: when the old day file has no `Agent:` line (old form, borders not sure), an old `person` or `navigator` part whose words are inside a part of the new text is not a lost part. Header files keep the exact compare (N5 unchanged).
- Tests only for gate-3; no product change for it.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| gate-1 day file: queued channel prompt in a person turn gives no part, answer stays `navigator` (s5) | `talk.rs:2756` `queued_notices_follow_the_turn_rules`: exact list of headings and words, `absent` of `hello from peer`, `<channel`, `<task-notification>`; `tests/cli.rs:59687` `loop_navigator_load_and_hook_read_queued_notices_as_notices`: day file ends with `## 10:07 navigator\nanswer to person`, no `hello from peer` |
| gate-1: queued channel in a task turn: no part, `report two` stays `navigator, turn: task` (s6) | same CLI test: `## 10:12 navigator, turn: task\nreport two`; unit test: `still task` after a queued channel in a task turn |
| gate-1: queued `<task-notification>` text in a task turn, `report after` stays task (s7) | same CLI test: `## 10:14 navigator, turn: task\nreport after`; unit test: `still channel` after a queued `task-notification` in a channel turn |
| gate-1: queued `task-notification` as the first record gives `navigator, turn: task`; after a person turn (running) it gives `navigator` (N1) | unit test: `background report` is `navigator, turn: task`, `answer to person three` is `navigator`; queued notices after `turn_duration` give `channel` and `task` turns; normal queued text `person words` is `person` and ends the task turn |
| gate-1 load file | same CLI test: exact load file: `background report` kept as last report before the person, `(10:10-10:12: 2 reports)`, `report after` as last report |
| gate-1 hook reader | same CLI test: `blt-loop hook compact` context has `## 10:03 person\nhello person\n\n## 10:07 navigator\nanswer to person\n` and no `report`, `hello from peer`, `<channel` |
| gate-1 fails without the fix | old `attachment` branch put back: unit test fails (left has `("person", "<channel source=\"peer\">hello from peer</channel>")` three times and `("navigator", "background report")`); CLI test fails at `tests/cli.rs:59738` (day file assert). Mutant `queued_notice` always starts the turn: unit test fails. Mutant without the `turn_duration` arm: unit test fails |
| N1 on real talks | probe with `jq` over all 1,153 local Claude transcripts in `~/.claude/projects`: 1,069 queued commands, 0 of them at the start of a transcript or right after a `turn_duration` with no user record between. So on these talks no queued command starts a turn; answers after queued notices stay `navigator` |
| gate-2 exact day file and load file, no duplicate | `talk.rs:3280` `refresh_writes_an_old_day_file_with_a_heading_line_once` (exact text, second refresh same bytes); `tests/cli.rs:59778` `loop_navigator_load_writes_an_old_day_file_with_a_heading_line_once` (exact day file, exact load file, `load --list` after it same bytes) |
| gate-2 fails without the fix | no-header branch turned off (`_ if false && ...`): unit test fails with an extra `## 13:01 person\nfirst line\n`; CLI test fails at `tests/cli.rs:59787` with `\n\n## 10:00 person\nfirst line\n` after the whole part |
| N5 still holds for old no-header files | `talk.rs:3318` `refresh_keeps_words_an_old_day_file_has_and_the_transcript_lost`: a `navigator` part the transcript lost stays, now with the header; header-file tests `refresh_keeps_words_the_transcript_lost`, `refresh_adds_no_copy_when_only_the_turn_mark_changed` pass |
| gate-3 old numbered states not read, kept byte for byte | `tests/cli.rs:60073` `loop_navigator_reads_no_old_numbered_state_and_keeps_it`: `1.txt` and `2.txt` with `OLD-STATE-MARKER` in the navigator state directory; `navigate`, `load`, `load --all`, `load --list` with and without a session: no marker and no `saved state` in any output or the load file; both files byte for byte |
| gate-3 fails with the deletion mutant | `read_talk` deleting `.txt` files: test fails at `tests/cli.rs:60095` (file read) |
| gate-3 fails on the old code | probe in a temporary project with the installed `blt-loop 1.5.7` (old code) and the same state directory: `navigate load` printed `--- saved state 1 ---` and `OLD-STATE-MARKER` lines; the new build printed no marker and `1.txt` stayed. Probe directory deleted |
| Round-03 items and older | unchanged; their tests pass in the full run |
| Manual compact check in live Claude Code | not verified (no live Claude Code session in this role); steps as in round 01 |
| macOS, Windows | not verified; the new code is string and JSON work only, no platform code |

## Contract notes

- CA1 (runs at both ends summarized): done. `reduced_form_keeps_words_and_sums_runs` and the new CLI test (runs `(10:04-10:04: 1 work lines)` and `(10:10-10:12: 2 reports)`); pass in the full run.
- CA2 (hook limit on the escaped JSON line): done. `hook.rs` `escapes_count_against_the_limit`; passes in the full run.
- CA3 (load file write error: stderr refusal with `Next:`, no lists): done. `loop_navigator_load_file_write_error_refuses_and_keeps_loaded_days` passes in the full run.

## Checks run

- `cargo fmt`: run; no change after it.
- `cargo clippy -q --all-targets -- -D warnings`: no output.
- `cargo test -q`: 14 lib, 180 bin, 1066 CLI (1 ignored), 23 prompt tests passed, 0 failed.
- Mutant runs in Evidence; each file was put back, the binary built again (a stale mutant binary was seen once in a probe and rebuilt), and the full run was after them.

## Disputed

- Items of the round-01 handoff `Disputed` stay as they are.
- Not disputed, a note on gate-2: "only the transcript parts" is kept for the gate's case. When an old no-header file has a `person` or `navigator` part whose words are in no part of the new text, the part stays (N5 and the navigator note of 08:48 go first: no word may be lost). Test `refresh_keeps_words_an_old_day_file_has_and_the_transcript_lost`.
- Not disputed, a note on gate-1: a queued notice after a turn whose end the transcript does not show (no `turn_duration`) keeps the running turn. This follows the navigator note of 09:28 ("in doubt the turn stays the person's").

## Unrelated problems recorded

- none.

Worktree: /config/workspace/Billet-b295
Branch: b295-load-the-navigator-s-talk-with-one-simple-command
Fingerprint: HEAD a99d0fe869f02551832de00916aaf73adfeb9418 diff 51092a11520f untracked e69de29bb2d1
Change: ad0e06e88fb9d81f4bc11088eea278045161b6b2
Change base: a99d0fe869f02551832de00916aaf73adfeb9418
Change tree: 5f2856b27e22bb3556ca485187d3fde8b1878ce2
