# Decision: B296, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Make `load --full` read no compact file

- Finding: `gate-1` accepted.
- Change: Read and check compact files only when the load uses them, not for `--full`. `load --full` keeps no compact text and adds no compact warning line (parse error, section fallback or unreadable file). It reads the day files as before B296, for `--full` alone and before or after `--today`, `--days N`, `--day DAY` and `--all`. `load --list` still reads compact files for the two sizes.
- Where: `src/loop/navigate/load.rs`, `read_talk`, `load` and `compact_day` call.
- Done when: With a broken or stale compact file and `load --full` (both orders, alone, and with each selection option), the output has no `Compact file of` line and the load file has the full day. The existing `--full` and `--list` tests keep passing. A new CLI test with a broken compact file fails on the round-01 code and passes with the change.

### D2 (P2) Make `--write` fail and keep state consistent when the draft cannot be removed

- Finding: `gate-2` accepted.
- Change: Check and handle the draft removal error in `navigate compact --write`. On failure, exit 2 with a refusal that names the draft path and the error, and print no final table, no `Compact file:` path and no success text. Do not leave the new compact file in place when the draft stays: keep the old compact file unchanged (or no compact file when none existed) and keep the draft. A successful write still replaces the compact file and removes the draft.
- Where: `src/loop/navigate/compact.rs`, `Action::Write` (the `remove_file` call at line 1328 and the compact file write before it), `tests/cli.rs` compact tests.
- Done when: A forced-failure test makes draft removal fail after a valid draft (for example, the compact directory is read-only or a helper makes removal fail): the command exits 2, stderr names the draft path and the error, stdout has no success table or `Compact file:` line, the old compact file has its old bytes and the draft still exists. On a writable directory, `--write` still removes the draft and writes the compact file. The test fails on the round-01 code.

### D3 (P2) Keep both sizes in `--list` for a readable compact file whose sections all fall back

- Finding: `gate-3` accepted.
- Change: Keep the parsed compact file's fallback text (or its size) on a day when every section fails the read check, so `--list` still prints `YYYY-MM-DD N KB, compact M KB` for a day with a readable compact file. M is the size of what a load with no `--full` reads for that day (with all sections failing, that is the normal size N). `Total:` still sums what that load reads. The warning line for each failed section stays, and a load still reads the normal day when every section fails. An unreadable or unparseable compact file may still print the warning and the normal size only.
- Where: `src/loop/navigate/compact.rs`, `compact_day` (the `used.is_empty()` return), `src/loop/navigate/load.rs`, `Day::compact` and `list`.
- Done when: With a one-section compact file whose quote is changed, `navigate load --list` prints the warning and `2026-12-16 1 KB, compact 1 KB loaded` (both sizes, not only `1 KB loaded`); `navigate load --day 2026-12-16` still reads the normal range with the warning. A CLI test covers this fallback and fails on the round-01 code. The existing `--list` tests keep passing.

### D4 (P3) Tell the navigator to propose sections for parts in no section

- Finding: `gate-4` accepted.
- Change: Add to the compact role text the rule from architecture decision 10: parts not in a section of the new draft (new talk, gaps, and parts named by `Left out:`) are in no section now, and the navigator proposes sections for them.
- Where: `loop/roles/compact.md` (Read and Sections and proposals), `tests/cli.rs` `loop_navigator_compact_role_texts_name_the_rules`.
- Done when: `loop/roles/compact.md` tells the navigator to propose sections for parts in no section, and the role-text test asserts that rule. The `navigate/compact` snapshot is updated if the role text snapshot changes and its prompt test passes.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All four findings are in the current contract and architecture; no contract change is needed. |

## Decided by the person

No new decision. The proposal defaults remain a rule for the navigator, and the compact file stays free of machine paths.

## Sources

- Round 01 `audit-gate.md`: findings `gate-1` through `gate-4`.
- Round 01 `handoff.md`, B296, `.blt/docs/4fa74a6e23/architecture.md`, `.blt/docs/4fa74a6e23/navigator-points.md`.
- Probe runs on the worktree binary with scratch state in `/config/workspace/Billet/tmp/probe-b296-full`, and mutant runs in `/config/workspace/Billet/tmp/b296-mut` (both removed).
