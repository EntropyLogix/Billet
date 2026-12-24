# Handoff: B296, round 02

## Summary

Round 02 fixes D1 to D4 of the round-01 decision and works the role text review (`.blt/docs/4fa74a6e23/role-text-review.md`, with the navigator's changes) into `loop/roles/compact.md`. `load --full` now opens no compact file; `--write` refuses and puts the old compact file back when it cannot remove the draft; `--list` keeps both sizes for a readable compact file whose sections all fall back; the role text tells the navigator to propose sections for parts in no section. The role text is now 86 lines, 703 words, 3778 bytes (round 01: 86 lines, 715 words, 3782 bytes).

## Changes

- `src/loop/navigate/load.rs`: `read_talk(dir, current, use_compact)` calls `compact::compact_day` only when `use_compact`; `load` passes `!full`, `--list` passes `true` (`--list` with `--full` is refused by `parse_load`). `Day` has `compact_file` (a compact file was read and parsed) and `compact_read` (compact files were read in this load). `list` prints `N KB, compact M KB` when `compact_file`, with M the size of `day.text(true)` (the normal text when no section is used). `day_list` prints `DAY (compact)` for a day kept as compact when this load read no compact file (only `--full`, in `Loaded before`).
- `src/loop/navigate/compact.rs`: `CompactDay` has `file: bool` and `Default`; `compact_day` sets `file: true` when the file was parsed, also when every section falls back (D3). In `Action::Write`, the old compact file bytes are read before the write; when `fs::remove_file(draft)` fails, the old bytes are written back (or the new file is removed when there was none), and the command refuses with exit 2: `cannot remove the draft PATH: ERROR`, `The compact file is as before: PATH` (or `cannot put back the compact file PATH: ERROR`), `Next: fix the problem, then run LOOP navigate compact DAY --write again` (D2).
- `loop/roles/compact.md`: D4 and the review (see Evidence).
- `loop/README.md`: `--write` failure on draft removal; `--full` and `DAY (compact)` in `Loaded before`; `--list` both sizes when no section is used.
- `tests/cli.rs`: three new tests, more assertions in `loop_navigator_compact_role_texts_name_the_rules`.
- `tests/snapshots/loop/navigate/compact/expected.json`: stdout with the new role text.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 `load --full` reads no compact file | `tests/cli.rs:89282` `loop_navigator_load_full_reads_no_compact_file`: the compact file is broken (`Choice: big`), `load --list` shows its warning, then for `--full` alone, `--full --all`, `--all --full`, `--full --today`, `--today --full`, `--full --days 2`, `--days 2 --full`, `--full --day D`, `--day D --full` (each a new session): exit 0, no `Compact file of` in stdout, `Loaded now: 2026-12-15 (3 KB)`, the load file has the full day text and no `Short form`. The existing `--full` and `--list` asserts in `loop_navigator_load_reads_a_day_through_its_compact_file` (`tests/cli.rs:89123`) pass. |
| D1 fails on round-01 code | Round-01 `read_talk`/`list`/`Action::Write` put back in place (copies kept in `/config/workspace/Billet/tmp/b296-r2`, restored and removed after), `cargo test -q --test cli -- loop_navigator_load_full_reads_no_compact_file ...`: panicked at `tests/cli.rs:89335` (`!out.contains("Compact file of")`) with `Compact file of 2026-12-15 not used: cannot read .../talks/2026-12-15.compact.md: bad Choice in section 2` |
| D2 `--write` refuses and keeps state when the draft stays | `tests/cli.rs:89360` `loop_navigator_compact_write_keeps_the_old_state_when_the_draft_stays`: `compact/` made 0500, `--write`: exit 2, stdout empty, stderr exactly `blt-loop: cannot remove the draft PATH: Permission denied (os error 13)\nThe compact file is as before: PATH\nNext: fix the problem, then run blt-loop navigate compact 2026-12-15 --write again\n`, draft has its bytes; with no compact file before, no compact file after; with an old compact file, its bytes are unchanged and its mode is 0600. With `compact/` writable, `--write` removes the draft and writes the compact file (old and new case). |
| D2 fails on round-01 code | same run: panicked at `tests/cli.rs:89375` (`code == Some(2)`): round-01 code exited 0 and printed `Compact file: .../2026-12-15.compact.md` |
| D3 `--list` keeps both sizes when all sections fall back | `tests/cli.rs:89408` `loop_navigator_load_list_keeps_both_sizes_when_all_sections_fall_back`: one-section `mixed` compact file, quote changed; `load --list` equals `{warning}2026-12-15 3 KB, compact 3 KB\nTotal: 3 KB\n`; `load --day 2026-12-15` starts with the warning and `Loaded now: 2026-12-15 (3 KB)` (not compact) and the load file equals the frame and the full normal day; `--list` again ends the day line with ` loaded`. The size is 3 KB, not the 1 KB of the decision example, because this day has a long part. |
| D3 fails on round-01 code | same run: panicked at `tests/cli.rs:89426` (round-01 `--list` printed `2026-12-15 3 KB` with no compact size) |
| D4 propose sections for parts in no section | `loop/roles/compact.md` Sections: `Parts in no section stay whole. Propose sections for them: new talk, gaps and the parts of a \`Left out:\` section.`; asserted in `tests/cli.rs:89551`. With that sentence changed in the file, the test panicked at `tests/cli.rs:89570`; with the file back, it passed. Round-01 text had no such sentence (gate-4). Snapshot `navigate/compact` updated; `cargo test -q --test loop_prompts`: 23 passed. |
| Review L12-14 (navigator change) | `## Read`: read the view whole only when a part of DAY is not in the context; to copy `From:`/`To:`, look up that one part in the view by its ID. Asserted in the role-text test. The read lines printed by the tool (N1 words) are not changed. |
| Review L16-18 (navigator change) | `Left out:` line: "Tell the person about it in one line." plus the D4 sentence. Asserted. |
| Review part 2 (navigator change: no feeling words) | First in `## Talk`: plain words in the language of the talk, not draft words, no whole table after each small change; the person can think aloud, stay with a memory or change their mind; do not push each answer toward a choice. No "warmly", "lightly" or "shared the day". Asserted as one block. |
| Review L22-24 | Range is from FROM-ID to TO-ID, both in; same ID twice for one part; "Parts in no section stay whole." |
| Review L33-36 | Added `other project work: \`short\`;`. The four contract defaults keep their exact lines (asserted). |
| Review L37-38 | Key words of the person in `"..."` marks. |
| Review L55 | `Give \`Text:\` when the choice, else the proposal, is not \`whole\` (a \`whole\` section may keep it).` Not "leave it out": architecture decision 7 says a `whole` section may keep a text. |
| Review L57-60 | `Quote:` lines are inside `Text:`; no `From` is the start of the part, no `To` is the end of the part. Matches `take` in `compact.rs`. |
| Review L69, L71-75, L76-78, L83 | Talk 1 starts with a first `--draft` when there is no table; 2 shows a section without a change; 3 changes on a decision or on a change, split or join; 4 does not add `Choice: whole` and "the rest is ok" sets only sections with no `Choice:`; 6 `--drop` only when the person wants no compact, a pause keeps the draft. |
| Review part 3 and "as short or shorter" | Removed `DAY below is the day in Day:.`, `The proposals are your rule; ...`, `The person answers in own words.`, the index and view descriptions (both files have them), the refusal line (the refusal prints `Next:`), one example. `wc -l -w -c`: 86 703 3778 (round 01: 86 715 3782). |
| Contract points 1-8 and forms [1]-[15] | Not changed in this round except the lines above; the round-01 tests pass (full suite). |

## Contract notes

None in the header.

## Checks run

- `cargo fmt`: done, no change left.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0.
- `cargo clippy -q --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test -q`: exit 0 (unit 14 and 191, CLI 1080 passed and 1 ignored, `loop_prompts` 23 passed).

## Disputed

- D1 and `Loaded before`: architecture decision 13 says `Loaded before` shows a day "in the form kept in the loaded-days file, with the size of that form now", and D1 says `--full` reads no compact file. Both cannot hold for a day loaded compact and not loaded now in a `--full` load (for example `--full --day 2026-12-14` after a compact load of 2026-12-15). I kept D1: that day is `2026-12-15 (compact)`, with no size (asserted at the end of `tests/cli.rs:89282`, written in `loop/README.md`). Round 01 printed `(1 KB, compact)` there. If the size is wanted, the load must read that one compact file with no warning line; that is a decision for the person or the architect.
- D3 example size: the decision names `1 KB`; the test day is 3 KB, so the test asserts `3 KB, compact 3 KB`. Same rule (M equals N when all sections fall back).

## Unrelated problems recorded

None.

The `blt-loop fingerprint` warnings name `loop/roles/compact.md`, `src/loop/navigate/compact.rs` and `tests/snapshots/loop/navigate/compact/{expected,recipe}.json`: they are new work files of this change and stay (not committed; no commit was asked).

Worktree: /config/workspace/Billet-b296
Branch: b296-make-a-shorter-form-of-a-day-s-talk-together-with-the-person
Fingerprint: HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff eecb3b1d4280 untracked afe33a57f800
