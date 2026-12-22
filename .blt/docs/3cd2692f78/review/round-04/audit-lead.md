# Audit: B249, round 04 (lead)

## Verdict

changes needed

## Code state

During the audit, `status B249` warned that the code changed after handoff. HEAD `da586d9b846c` and tracked diff `7915f9a67a9e` still matched. `git status --short --untracked-files=all` showed an extra untracked `.blt/docs/3cd2692f78/review/round-03/handoff.md` in the issue worktree; the untracked hash was `25bfb2eec416`, not `e69de29bb2d1`. The extra file was an old loop document, not product code. The warning cleared on the next status check; the audited source diff did not change.

## Findings

### lead-1 (P1) Replay turns an expired wait into a block for the whole round

- Kind: normal use
- Where: `src/loop/usage.rs:929-951`, `src/loop/engine/driver.rs:944-948,2005-2029`.
- Problem: The scan returns the same result for an expired deadline and a limit without a reset. The engine saves `1` for both and does not take that entry again in the round. This makes the result depend on whether the runner read the finished log before it stopped.
- Reproduce: In a copy, run a role with one Devin entry. Its first run ends at `14:05 UTC` with `Your limit will reset in 11 minutes (at 14:16 UTC).` Leave the completed session for the runner to read by removing its test `engine_done` file and `used2-dev-01-*` mark after stopping the runner. Resume the same round at `14:17 UTC`. The engine saves `used2-dev-01-...=1` and stops with `no agent left`. With the timed mark already saved, `loop_cruise_waits_for_a_devin_usage_limit_reset` starts Devin again at `14:16 UTC`.
- Expected: A saved log keeps its original deadline. The same entry is available after that deadline even if the runner first reads the log then. Messages with no reset still use the no-reset behavior.

### lead-2 (P1) A real Devin message releases the entry before its printed reset time

- Kind: normal use
- Where: `src/loop/usage.rs:185-238,740-757`, `tests/cli.rs:15246-15291`; catalog `D1`.
- Problem: The parser returns the relative duration before reading the UTC time in the same real message. The two values differ in the local logs.
- Reproduce: Use the last line of `~/.local/state/blt-loop/1b2408948e7efc00/81c27c2243/sessions/01/log` as the Devin output with exit 1 and the source `ended=2026-12-20T14:19:26Z`. The line says `Your limit will reset in 33 seconds (at 14:21 UTC).` The CLI probe starts the next agent but saves `1797776399` (`14:19:59 UTC`), not `1797776460` (`14:21 UTC`). The current catalog test uses a different end time and expects only the relative duration.
- Expected: Keep this entry limited until the stated `14:21 UTC` reset. Keep using the duration when that is the only reset given.

### lead-3 (P1) A quota check that starts with quota words can still switch agents

- Kind: normal use
- Where: `src/loop/usage.rs:1062-1086,1292-1307`; `tests/cli.rs:15341-15470`.
- Problem: A match at the start of an error is enough even if the rest says that a quota check failed. Round 03 D9's tests place the quota words later, so they miss this case.
- Reproduce: Make the first agent exit 1 with `Error: Quota exceeded check failed: permission denied.` In a CLI probe the engine reports `usage limit`, starts the next agent, and closes the issue. There is no evidence the quota was exceeded.
- Expected: Take the ordinary failure path and end as `failed` with no switch to the next entry for a usage limit.

### lead-4 (P1) A failed write can mark the session done without saving its limit

- Kind: forced failure
- Where: `src/loop/engine/driver.rs:787-792,925-949,1018-1020`, `src/loop/engine.rs:446-454`.
- Problem: The limit path writes `engine_done` before saving the limit mark. If the write fails or the runner stops between the two writes, the session is not read again and the wait is lost.
- Reproduce: Start a fake AGY agent blocked on a pipe. While it is blocked, make `engine.loop-tmp` a directory. Release the agent with `error: Individual quota reached. Resets in 2h23m12s.` After the runner exits, the CLI probe finds `sessions/01/engine_done` but no `used2-dev-01-*` mark.
- Expected: If the limit mark cannot be saved, leave that session ready to be read again. A done session must not lose its limit mark.

### lead-5 (P2) Some catalog entries do not give a usable source

- Kind: normal use
- Where: `handoff.md:75,82-83`.
- Problem: `C1` claims 14 local logs but prints ten paths, nine of which omit `/sessions/`. `O1` cites file names and a prior finding but gives no source link. `P1` puts two existing test fixtures in the same row as the one documented form without marking them as fixtures.
- Reproduce: Expand the ten `C1` paths as printed and check for `log`: only `127da3/sessions/02/log` exists. Read `O1` and `P1` against the linked sources in round 03 `lead-2` and Pi issue #983. The OpenCode source links can be opened, but they are not links in the catalog, and the two extra Pi fixtures do not come from #983.
- Expected: Give valid log paths and direct links for each catalog form. Mark existing regression fixtures as such instead of listing them as part of the one documented Pi form.

## Verified claims

- Contract notes: `blt show B249` lists no contract note IDs. `blt show B253` lists the dropped forms, dates and zones as a proposal. Round 03 D1, D4, D5 and the out-of-scope parts of D2, D6, D7 and D10 are not needed under the new contract.
- Local sources: A scan of terminal error lines and error events in 636 local logs found 95 completed logs with the listed limit notices: 4 AGY, 14 Claude, 46 Codex and 31 Devin. No additional terminal limit form turned up. One Devin session had no `exit` at scan time. I checked the four AGY source logs, both Devin reset fields and the `C1` paths. I checked OpenCode v2.5.1 `to-session-error.ts` and `noninteractive.ts`, and Pi issue #983, against the two documented forms.
- Catalog cases: `loop_cruise_handles_*_usage_limit_catalog` checks the next entry, no retry of the failed entry, and the saved mark. The AGY tests check both real forms and their compact waits. OpenCode D2 and Pi D3 retain their structured wait; the Go access and Pi 529 cases stay failures. The Devin mark gap is in `lead-2`.
- Prior failures and replay: D6's Warsaw offset and fallback work; D8's 529 cases and the D9 checks and denials from round 03 stay failures. D7's original future deadline stays fixed in the file scan, but the stopped-run probe finds a gap after expiry (`lead-1`). The expanded plain failure probe finds the prefix case (`lead-3`).
- Gates: `cargo fmt --all -- --check`, `git diff --check`, native and `x86_64-pc-windows-msvc` Clippy with `-D warnings`, Windows `cargo check` for `blt-loop`, and `cargo +1.89 check --all-targets` passed. The locked offline usage tests passed (15); the `loop_cruise_` tests passed (103); the full suite passed (1021 passed, 1 ignored). The new audit probes ran in a temporary copy, not in the issue worktree.
- Files: checked by a probe. The file scanner returned no limit for a missing log, a directory in place of a readable log, an empty log and unrelated text. It found limits in a tool-shaped log with a saved `ended` time. The mtime case is covered by `usage_limit_keeps_recorded_deadline_on_replay_and_drops_expired_wait`.
- Failure mid-change: checked by a probe. The write failure leaves done without the limit mark (`lead-4`).
- Parallel work: checked by a probe. Two issues ran in one `--parallel 2` run with the same first agent. Only the issue with the AGY limit switched to Codex; the other issue finished with AGY and no limit mark. Main moving is not used by the scanner; it reads the issue's own session log, time and mark.
- Repository layout: not used here, because parsing a session file and saving its mark do not inspect submodules, nested checkouts, renames or Git history.
- System: checked by a probe without host zone files (`TZDIR` points to an absent directory), plus the Windows compile and Clippy checks. Another Git version, long paths and case-insensitive paths are not used by limit matching; the file names come from the session state and the reported zone name is exact.
- Restart or stop: checked by a probe. Reading AGY and Claude logs before and after expiry keeps the same deadline in the scan; a restarted runner can still lose access to the entry (`lead-1`).
- Mutants in a temporary copy: existing focused tests caught each change: ignore the OpenCode type; add one second to its wait; read Pi's JSON from the wrong key; move the Warsaw autumn switch by one hour; keep a past deadline; count a 529 as a limit; match a quota phrase in the middle of a failure; make a compact minute 61 seconds. Each failed an assertion, not a build. The catalog source point is text and does not need a mutant. The extra failure, replay, and deadline gaps above have CLI probes.

## Not verified

- Native Windows execution was not available. The missing-zone probe and cross-target checks are listed above.
