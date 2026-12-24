# Handoff: B296, round 03

## Summary

Round 03 fixes lead-1 to lead-3 of the round-02 decision, in the ways the navigator chose for Adam in `questions/09-lead.md`. `--write` refuses before it writes anything when an old compact file is there but cannot be read (lead-1, "the short way"). In `Loaded before` the mark `compact` now comes only from the loaded-days file: `DAY (N KB, compact)` with no `--full` (N is what this load would read, the normal size on fallback), `DAY (compact)` with `--full` (lead-2). A draft that is there but cannot be read is named with its path and error by `--write` and by `navigate compact DAY`; neither says there is no draft (lead-3).

## Changes

- `src/loop/navigate/compact.rs`: new `unreadable(what, path, error, next)` (`compact.rs:1240`) makes the refusal `cannot read WHAT PATH: ERROR` plus `Next:`. In `Action::Write`, the draft read (`compact.rs:1309`) tells `NotFound` (the old `no draft of a compact for DAY` refusal) from other errors (`cannot read the draft PATH: ERROR`, `Next: fix the problem, then run LOOP navigate compact DAY --write again`). The old compact file read (`compact.rs:1339`) gives `Some(bytes)`, `None` only on `NotFound`, and for other errors refuses with `cannot read the compact file PATH: ERROR` and the same `Next:` before the new file is written. So the rollback always has the old bytes, or there was no old file. The show and `--draft` read of the stored draft (`compact.rs:1447`) refuses on errors other than `NotFound` with the path and error; `Next:` says to run `navigate compact DAY` again (show) or to give the draft again with `--draft`. `--drop` is not changed (it removes the file, which needs no read).
- `src/loop/navigate/load.rs`: `Loaded now` and `Not loaded` entries get `compact: day.uses_compact(!full)` (`load.rs:368`, `load.rs:375`); `Loaded before` entries keep the kept form from `loaded/AGENT-SID` as before. `day_list` (`load.rs:180`) now marks `compact` when the entry's form is compact, not only when compact text was read: kept compact with `--full` is `DAY (compact)`, kept compact without `--full` is `DAY (N KB, compact)` with N the size of `day.text(true)` (the normal text when no section is used or the file cannot be read). `loaded.set` (`load.rs:384`) takes `shown.compact`, which is now the same value as before.
- `loop/README.md`: the unreadable draft refusal, the `--write` refusal on an unreadable old compact file, and the `Loaded before` rule in the words of the decision.
- `tests/cli.rs`: new test `loop_navigator_compact_names_an_unreadable_draft_or_compact_file` (`tests/cli.rs:89423`); more asserts at the end of `loop_navigator_load_full_reads_no_compact_file` (`tests/cli.rs:89282`) and `loop_navigator_load_list_keeps_both_sizes_when_all_sections_fall_back` (`tests/cli.rs:89498`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| lead-1 unreadable old compact file is kept | Case group: `Action::Write` takes a read error on the old compact file as "no old file". Cases: old file unreadable with draft removal failing (the gate's probe), old file unreadable with draft removal working (would also replace a file the tool could not put back). One fix covers both: refusal before the write. `tests/cli.rs:89423`: old compact file `chmod 000`, `compact/` `chmod 0500` (the gate's setup), `--write`: exit 2, stdout empty, stderr exactly `blt-loop: cannot read the compact file PATH: Permission denied (os error 13)\nNext: fix the problem, then run blt-loop navigate compact 2026-12-15 --write again\n`, old compact bytes unchanged, draft unchanged. Readable-old and no-old cases: `loop_navigator_compact_write_keeps_the_old_state_when_the_draft_stays` passes unchanged. |
| lead-1 fails without the fix | `compact.rs:1339-1351` put back to `let old = fs::read(&file_path).ok();` (copy in `/config/workspace/Billet/tmp/b296-r3`, restored with `cmp` and removed after), `cargo test -q --test cli -- loop_navigator_compact_names_an_unreadable`: panicked at `tests/cli.rs:89446` `called Result::unwrap() on an Err value: Os { code: 2, kind: NotFound, ... }`: the old compact file was gone, as in gate-1. |
| lead-2 `Loaded before` keeps `compact` from the loaded-days file | Case group: `day_list` took the mark from the compact text of this load. Cases and tests: (a) `--full`, kept compact: `Loaded before: 2026-12-15 (compact)` (`tests/cli.rs:89352`, unchanged); (b) no `--full`, compact file cannot be read (`Choice: big`): `Loaded before: 2026-12-15 (3 KB, compact), 2026-12-14 (1 KB)` and the loaded-days file still `day 2026-12-15 compact` (`tests/cli.rs:89356-89370`); (c) no `--full`, file parses but all sections fall back: session `sk` loads `2026-12-15 (1 KB, compact)`, quote changed, `load` ends with `{warning}Loaded now: none\nLoaded before: 2026-12-15 (3 KB, compact)\n...` (`tests/cli.rs:89540-89553`); (d) good compact file: `Loaded before: 2026-12-15 (1 KB, compact)` (`tests/cli.rs:89161`, unchanged); (e) a day kept normal (`day 2026-12-15` after a `--full` load): `Loaded before: 2026-12-15 (3 KB)` for `load` and `load --full` (`tests/cli.rs:89186`, unchanged). `Loaded now` and `Not loaded` keep `compact` only when read through the compact file (`tests/cli.rs:89219` and the round-02 fallback assert `Loaded now: 2026-12-15 (3 KB)` at `tests/cli.rs:89525`). |
| lead-2 fails without the fix | `load.rs` put back to the round-02 lines (`compact: !full`, `shown.day.uses_compact(shown.compact)` in `day_list` and `loaded.set`), same copy and restore: `loop_navigator_load_full_reads_no_compact_file` panicked at `tests/cli.rs:89361` with `Loaded before: 2026-12-15 (3 KB), 2026-12-14 (1 KB)`; `loop_navigator_load_list_keeps_both_sizes_when_all_sections_fall_back` panicked at `tests/cli.rs:89549` with `Loaded before: 2026-12-15 (3 KB)`. |
| lead-3 unreadable draft is named | Case group: a draft read error taken as no draft. Cases: `--write` (`compact.rs:1309`), show and `--draft` read back (`compact.rs:1447`). `tests/cli.rs:89423`: draft `chmod 000`; `--write`: exit 2, stdout empty, stderr exactly `blt-loop: cannot read the draft PATH: Permission denied (os error 13)\nNext: fix the problem, then run blt-loop navigate compact 2026-12-15 --write again\n`; `navigate compact 2026-12-15`: exit 2, stdout empty (no `Draft: none`, no role text), stderr `blt-loop: cannot read the draft PATH: ...\nNext: fix the problem, then run blt-loop navigate compact 2026-12-15 again\n`; draft and compact bytes unchanged. Readable draft after `chmod 600`: header `Draft: PATH`, `--write` works; absent draft: `blt-loop: no draft of a compact for 2026-12-15` (same test, end). The `--draft` read-back case is not tested: the command writes the draft just before, so a read error there cannot be made from a test without a race. |
| lead-3 fails without the fix | Both reads put back to round 02 (same copy and restore): panicked at `tests/cli.rs:89467`, left `blt-loop: no draft of a compact for 2026-12-15\nNext: ...`. Only the show read put back: panicked at `tests/cli.rs:89469` (exit 0 with `Role:  compact` output instead of exit 2). |
| Contract points 1-8 and forms [1]-[15], other parts | Not changed in this round; round-01 and round-02 tests pass (full suite below). |

## Contract notes

None in the header.

Contract text: the decision (lead-2) says form [13] was changed with `blt update B296 --if-hash 3bbcb646b5e09ce8`, and the lead's note of 14:32:59 says so too. But `cd /config/workspace/Billet && blt show B296` (Hash `e33ccd0fac5a888c`) still has the old line 69 (`In the lists a day read or loaded through its compact file is ...; Loaded before uses the kept form; ...`), and `grep` finds the approved text only in `review/round-02/decision.md`. The code, tests and README follow the approved text of the decision. I did not update the issue: the person did not decide it in this session. The navigator or the person must still put the approved text into form [13].

## Checks run

- `cargo fmt --check`: exit 0.
- `cargo clippy -q --all-targets -- -D warnings`: exit 0.
- `cargo clippy -q --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`: exit 0.
- `cargo test -q`: exit 0 (unit 14 and 191, CLI 1081 passed and 1 ignored, `loop_prompts` 23 passed).

## Disputed

None.

## Unrelated problems recorded

None.

The `blt-loop fingerprint` warnings name `loop/roles/compact.md`, `src/loop/navigate/compact.rs` and `tests/snapshots/loop/navigate/compact/{expected,recipe}.json`: they are new work files of this change and stay (not committed; no commit was asked).

Worktree: /config/workspace/Billet-b296
Branch: b296-make-a-shorter-form-of-a-day-s-talk-together-with-the-person
Fingerprint: HEAD 99fc27613cc210008cc2e508f456bc9878f9b32a diff a203154bfd02 untracked e281540312c6
