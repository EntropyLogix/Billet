# Handoff: B296, round 01

## Summary

`navigate compact [DAY] [--draft | --write | --drop]` is in: part IDs, an index and a view, a checked draft on stdin, quotes copied by the tool, a compact file that `load` reads per section and falls back from, `load --full`, both sizes in `--list`, the draft notice, the role text `loop/roles/compact.md`. The navigator points N1 to N3 are done. Two earlier dev sessions of this round stopped (exit 1) with most of the code written and no handoff; this session read that work against the contract, fixed what did not match, added the missing prompt snapshot, and ran the gates.

Changes in this session on top of the work it found:
- Compact file: each quote heading now has the part's time, kind and ID (`Quote N: HH:MM KIND ID, bytes: SIZE`), as contract [6] asks ("in the compact file and the load file each quote has a heading with its time and kind"). The reader takes the byte count from the end of that line.
- The second read line now has the exact words of N1: `(another session, an older day, after a compaction)` (it said "a compacted context"), in the code, the role text and the test.
- The table test in `tests/cli.rs` had an assertion that was always true (`... || out.contains("\nBefore: ")`); it now reads the `Before:`/`after:` line and the row sizes and checks them.
- New snapshot case `tests/snapshots/loop/navigate/compact` and the `compact` witness in `tests/loop_prompts/prompts.rs`, so `all_prompt_sources_have_snapshot_output` passes (it failed with `loop/roles/compact.md: no snapshot case`).

## Changes

- `src/loop/navigate/compact.rs` (new): command parse, FNV-1a part IDs with `-N` for equal parts, words of a part, `DayView` (reduced form per day file with IDs), draft parser with the `\` escape, all draft checks of [7], quotes (`take`), table and sizes, view and index files, compact file writer and reader, check on read, new draft from a compact file with `Left out:` lines, `Nav::compact`, unit tests.
- `src/loop/navigate/talk.rs`: `pieces()` gives the reduced form as items (kept part or bracket line, with times); `reduced()` is now only for tests and gives the same text as before. `kind_name` and `DayFile::sid` are `pub(crate)`.
- `src/loop/navigate/load.rs`: `parse_load` with `--full`; per day a normal and a compact text; loaded-days file with `day DAY compact`; lists with `(N KB, compact)`; `--list` with `N KB, compact M KB`; draft notice lines; `refreshed()` shared with `compact`.
- `src/loop/navigate.rs`: dispatch of `compact`.
- `src/loop/help.rs`, `src/loop/text.rs`, `tests/snapshots/usage.json`, `tests/snapshots/loop/navigate/{place,start}/expected.json`: usage and help.
- `loop/roles/compact.md` (new), `loop/roles/navigator.md`, `loop/README.md`.
- `tests/cli.rs`: four new tests and changes in the load usage tests; `tests/loop_prompts/prompts.rs` and `tests/snapshots/loop/navigate/compact/` (new).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Point 1, [11] `navigate compact [DAY]`, header, today by default | `tests/cli.rs:88873` `loop_navigator_compact_keeps_a_checked_draft_and_writes_the_compact_file`: output starts with `Role:  compact\nRoot: ...\nDay:   2026-12-15\nDraft: none\nCompact file: none\n` (88897); no DAY with `BLT_LOOP_TEST_NOW=2026-12-15T23:00:00Z` gives `Day:   2026-12-15` (call at line 89086) |
| [11] no talk on DAY, usage refusals | `tests/cli.rs` same test, after line 89086: `blt-loop: no talk on 2026-12-14\nNext: ...`, exit 2; bad date, `today`, two options, option before date, two dates, extra word, `--full`: exit 2 with the usage |
| Point 2, [15] role text: table, proposals, defaults, undecided stays whole, "the rest is ok", yes before `--write`, after a compaction run again | `tests/cli.rs:89378` `loop_navigator_compact_role_texts_name_the_rules` (exact default lines, rules); `loop/roles/compact.md` printed in full, checked by snapshot witness `tests/loop_prompts/prompts.rs` `"compact"` and case `tests/snapshots/loop/navigate/compact` |
| Point 3, [6] tool copies quotes, refuses a piece not in the original; one changed letter in `From` or `To` refused | unit `compact.rs:1750` `quotes_take_bytes_from_the_words`; unit `compact.rs:1600` cases `From: alphb` / `To: gammb`; CLI `tests/cli.rs:88953` `From: zażółd` refused with `section 2 "Code": From not found in ID`, exit 2, no draft kept |
| Point 4, [5] short-form line (short form, topic, times, day file); pointer on one line | `tests/cli.rs:89123` `loop_navigator_load_reads_a_day_through_its_compact_file`: load file equals text with `(Short form of the talk "Code", 10:01-10:06, original in 2026-12-15-claude-s1.md)`; `tests/cli.rs:89282` pointer line `(Short form of the talk "Two", 09:06-09:06, original in ...) Pointer two.` |
| Point 5, no part lost (section, gap, talk after the compact, second session not covered) | `tests/cli.rs:89282` `loop_navigator_compact_loses_no_part_of_a_day`: each block of the full day is in the compact load or is a covered part (`blocks == 11`); table lines `09:00-09:00 in no section` and `09:04-09:05 in no section` |
| Point 6, [7] draft kept apart, 0600/0700, old draft kept after a refusal; `load` never reads it, notice | `tests/cli.rs:88873`: `mode_of` 0o700 / 0o600; overlap draft refused and stored draft unchanged (88991); `load --list` and `load --day` print `Draft of a compact: 2026-12-15 (blt-loop navigate compact 2026-12-15 to go on)` (89017) |
| [7] each problem line | unit `compact.rs:1600` `each_draft_problem_has_its_line`: every line form of architecture decision 7, one case each. `Text:` given twice cannot happen: after `Text:` every line up to the next `# ` line is text |
| [7] escaped lines stay text | unit `compact.rs:1797` `escaped_text_lines_stay_text` (`\Quote:`, `\From:`, `\To:`, `\# `, `\\`); CLI `\Quote: no quote` kept in compact file and load file |
| Point 7, [9] one compact file next to the day files, no machine path, names day files, `compact` writes no day file | `tests/cli.rs:88873`: no home path, no `Transcript` in it; day file bytes equal before and after (89079); unit `compact.rs:1856` day file lines `Agent:`, `Session:`, `Time:` |
| [10] new draft from the compact file, same sections, choices, texts, quotes; failing section left out, its parts in no section | unit `compact.rs:1856` (round trip, same compact file again); unit `compact.rs:1945` `a_changed_section_is_left_out_of_a_new_draft` (`Left out: section 3 "Words": quote of ID changed`, unknown ID after a changed part, table line `10:02-10:05 in no section`); CLI draft from compact file (89070) |
| [8] undecided section written whole | `tests/cli.rs:88873` `--write` table row 3 `short`/`whole`, compact file ends `Proposal: short\nChoice: whole\n` |
| [6] quotes byte for byte: multi-byte, leading/trailing spaces, heading-form line; quote heading with time, kind, ID | unit `compact.rs:1856`: blocks `Quote 1: 10:03 person ID, bytes: N\ngęślą jaź\n`, `"  lead and trail  "`, `line one\n## 10:00 person\nline three`; read back with `copies` equal; CLI line 89048 |
| [2] part IDs stable, one byte changes it, `-2`/`-3` | unit `compact.rs:1546` `part_ids_are_fixed_change_with_one_byte_and_number_equal_parts` (fixed value `f1754ebb`, FNV-1a test vectors) |
| [3] words of a part | unit `compact.rs:1588` |
| Point 8, [13] load through compact file, check on read with warning, unreadable file | `tests/cli.rs:89123`: `Loaded now: 2026-12-15 (1 KB, compact)`; changed quote letter (89237) gives `Compact file of 2026-12-15: section 2 "Code" not used, read in the normal way: quote of ID changed` and the range read normally; `nonsense` file (89261) gives one warning and the full day |
| [13] `--full` both orders, alone, with other options; refused with `--list` or twice | `tests/cli.rs:89123` sessions s2-s6 (`--full --day`, `--day --full`, `--full`, `--full --today`, `--days 1 --full`); `tests/cli.rs:59275` `--full --list`, `--list --full`, `--full --full` refused with usage |
| [13] loaded forms, old loaded-days file | `tests/cli.rs:89123`: `day 2026-12-15 compact` (89157); `--full` after it reads full and makes line `day 2026-12-15`; normal load after that loads nothing; old file written by hand (89226) keeps its meaning |
| [13] `--list` both sizes, `Total` | `tests/cli.rs:89123` `2026-12-15 3 KB, compact 1 KB loaded\nTotal: 1 KB\n` |
| [12] table form, sizes with one decimal, before/after | `tests/cli.rs:88873` `row_is` (one decimal), `Before: X KB, after: Y KB` as last line, `before >= 2.5`, `after < 1.0`, whole row same size, mixed row smaller |
| N1 index file and read lines | `tests/cli.rs:88873`: each ID once in the index and once in the view, in time order, `ID HH:MM ` form; `index_text.len() * 4 < view_text.len()` (88946); read lines exact |
| N2 role text | `tests/cli.rs:89378`: "Write the texts in the language of the talk.", "Do not ask about each section"; `loop/roles/compact.md` "Talk" point 2 (show a section on request before a change) |
| N3 read lines before the role text and at the end | `tests/cli.rs:88873`: output starts with header + read lines + `--- instructions ---`, ends with the read lines |
| Docs agree: README, help, usage, role texts | `tests/cli.rs:89378` (README forms, navigator role), `tests/cli.rs:32834` usage forms, `tests/snapshots/usage.json`, snapshot `navigate/compact` |

## Contract notes

None in the header.

## Checks run

- `cargo fmt`: no change after it.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0.
- `cargo clippy -q --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test -q`: all pass (14, 191, 1077 + 1 ignored, 23 prompt tests), exit 0.
- `cargo test -q --test loop_prompts` run more than once: the new snapshot case is stable.

## Disputed

- Contract "`--draft`: as above, then the table". Read as: register and refresh as above, then header and table; `--draft` does not print the role text again. Architecture decision 11 says the same ("reads the draft on stdin, checks it, stores it, prints the table"). Test: `tests/cli.rs:88873` (`--draft` output starts with the header and `--- table ---`).
- Part ID [2]: 8 hex characters from a 64-bit hash; the code folds the two 32-bit halves with XOR (`compact.rs` `part_id`). The contract does not say how 64 bits become 8 characters; this keeps all 64 bits in the ID.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b296
Branch: b296-make-a-shorter-form-of-a-day-s-talk-together-with-the-person
Fingerprint: HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff a076096e3919 untracked f3e1a40b2315
