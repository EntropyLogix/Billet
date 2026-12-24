# Handoff: B296, round 04

## Summary

Round 04 does what the navigator's note of 15:03:58 names: lead-2, lead-3 and N4. lead-1 needed no code: the navigator put the approved text into form [13] (`blt show B296` line 69, Hash `3162603cc07006bc`, matches the round-03 decision text word for word). The top-level navigate usage now prints `compact [YYYY-MM-DD] [--draft | --write | --drop]` (lead-2). A refused `load` prints the draft notices after the warning lines, before the refusal (lead-3). The ID of a part is now made from the day file name, the kind and the words, not from the heading with its time, so a run in another time zone gives the same IDs and the compact file still matches (N4, contract [2]).

## Changes

- `src/loop/help.rs:37`: `NAVIGATE_USAGE` has `compact [YYYY-MM-DD] [--draft | --write | --drop]`; `tests/snapshots/loop/navigate/place/expected.json` follows.
- `src/loop/navigate/load.rs`: `load_refused` (`load.rs:465`) takes `notices` and prints `warnings` then `notices` before the refusal; the load file write error passes the `notices` that `load` computed.
- `src/loop/navigate/compact.rs`: new `kind_word` (`compact.rs:52`: person, navigator, report; the index line uses it too, same words as before). `part_id(name, kind, raw)` (`compact.rs:60`) hashes `NAME \n KIND \n WORDS` with FNV-1a, WORDS from `words(raw)` [3]; the heading line (time, `lines: N`) is not in the hash. Folding to 8 hex and `-2`/`-3` are not changed.
- `loop/README.md`: the ID paragraph names the name, kind and words, and says the time is not in the hash.
- `tests/cli.rs`: new tests `loop_navigator_load_refusal_names_a_draft_of_a_compact` (`tests/cli.rs:89125`) and `loop_navigator_compact_file_still_matches_in_another_time_zone` (`tests/cli.rs:89160`); new asserts at the end of `loop_navigator_compact_keeps_a_checked_draft_and_writes_the_compact_file` (`tests/cli.rs:89113`).
- `src/loop/navigate/compact.rs:1623` unit test `part_ids_are_fixed_change_with_one_byte_and_number_equal_parts`: new rule.
- `tests/snapshots/loop/navigate/compact/expected.json`: the two IDs are new (`78044412`, `092f8e4d`); nothing else changed.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| lead-1 contract [13] | No code change. `cd /config/workspace/Billet && blt show B296` line 69 is the text of the round-03 decision, lead-1; navigator note 15:03:58 "lead-1 is done (the navigator updated [13])". Code and tests of round 03 follow it (full suite passes). |
| lead-2 one usage form | Case group: the compact form in `NAVIGATE_USAGE` differs from the compact command usage. Only place: `help.rs:37` (grep for `draft\|--write` in `src`, `tests`, README: no other). Test `tests/cli.rs:89113-89121`: takes the form from the compact command usage line, runs `navigate remove nothing` (prints `NAVIGATE_USAGE`), exit 2, stdout empty, stderr has `\| compact [YYYY-MM-DD] [--draft \| --write \| --drop] \|`. |
| lead-2 fails without the fix | `help.rs` put back to `[--draft\|--write\|--drop]` (copy in `/config/workspace/Billet/tmp/b296-r4`, restored, `cmp` same, removed): `cargo test -q --test cli -- loop_navigator_compact_keeps_a_checked` panicked at `tests/cli.rs:89120`. |
| lead-3 draft notices in a refused load | Case group: a refusal path of `load` that prints warnings but not notices. Only path: `load_refused` (one caller, the load file write). `--list` and a normal `load` already print both (`tests/cli.rs:89017` and on, unchanged). Test `tests/cli.rs:89125`: draft kept with `--draft`, `load/claude-s1.md` made a directory, `load --day 2026-12-15`: exit 2, stdout empty, stderr is `Draft of a compact: 2026-12-15 (blt-loop navigate compact 2026-12-15 to go on)\n` then exactly two lines `blt-loop: cannot write PATH: ...` and `Next: fix the problem, then run blt-loop navigate load --day 2026-12-15`. |
| lead-3 fails without the fix | `load_refused` loop put back to warnings only (`chain(&[])`), same copy and restore: panicked at `tests/cli.rs:89144`, stderr began with `blt-loop: cannot write ...: Is a directory (os error 21)`, no notice. |
| N4 / [2] ID without time | Unit test `compact.rs:1623`: ID is FNV-1a of `2026-12-15-claude-s1.md\nperson\nhello` folded; same ID for heading `10:00`, `11:00` and `09:00 person, lines: 1` with no final newline; other ID for one changed byte, for kind navigator, for kind report, for another day file name; two report kinds (`turn: task`, `turn: channel`) give one ID (both are "report" in [2]); equal parts get `-2`, `-3` in file order; 8 lowercase hex. |
| N4 test of navigator-points.md | `tests/cli.rs:89160`: day file and compact file made with `TZ=UTC` (day file has `## 10:00 person`); `load` with `TZ=XXX-1`: exit 0, stderr empty (no `not used` warning), day file now has `## 11:00 person` and no `## 10:00 person`, `Loaded now: 2026-12-15 (1 KB, compact)`, load file has the short texts and not the long navigator part; `navigate compact 2026-12-15` in that zone: index line `ID 11:00 person`, all IDs equal to the UTC IDs. No part crosses midnight. |
| N4 fails without the fix | `part_id` put back to hash the raw bytes with the heading (same copy and restore): panicked at `tests/cli.rs:89187` (`Loaded now` was not compact; the output began with the notes start, so sections fell back). |
| Contract points 1-8 and forms [1]-[15], other parts | Not changed in this round; tests of rounds 01-03 pass (full suite below). |

## Contract notes

None in the header.

The hash input of [2] is `NAME`, `\n`, `KIND`, `\n`, `WORDS`. The contract names the three parts and not a byte between them; the newlines keep the parts apart. The IDs of compact files made before this round change; the compact feature is not released, so no old files are to keep.

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0.
- `cargo clippy -q --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test -q`: exit 0 (unit 14 and 191, CLI 1083 passed and 1 ignored, `loop_prompts` 23 passed). The first run failed only in `loop_prompts` (`navigate/compact` snapshot: the two IDs of the new rule); after the ID update in `expected.json` all passed.

## Disputed

None.

## Unrelated problems recorded

None.

The `blt-loop fingerprint` warnings name `loop/roles/compact.md`, `src/loop/navigate/compact.rs` and `tests/snapshots/loop/navigate/compact/{expected,recipe}.json`: they are new work files of this change and stay (not committed; no commit was asked).

Worktree: /config/workspace/Billet-b296
Branch: b296-make-a-shorter-form-of-a-day-s-talk-together-with-the-person
Fingerprint: HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff 76c69f175dad untracked e73a40aa9d03
