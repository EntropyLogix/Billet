# Audit: B249, round 06 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `da586d9b846cfa53ed25834b064d792d78bd98fd`,
diff `94b9e0b15e15`, untracked `e69de29bb2d1`. No contract notes.

## Findings

### lead-1 (P1) A Claude reset at session end moves to the next day

- Kind: normal use
- Where: `src/loop/usage.rs:608-630,1361-1367`.
- Problem: The Warsaw clock in catalog form `C1` must be later than the saved session end to use that day. When the session ends at the stated reset, Billet moves the deadline one day forward and blocks the Claude entry.
- Reproduce: In a test run with Claude then Codex, make Claude exit 1 with `You've hit your 5-hour limit · resets 10:10am (Europe/Warsaw) · out of usage credits`. Set the clock to `2026-12-20T09:10:00Z` so the saved session end is the stated reset. The CLI probe ran Codex and saved `1797844200` (Dec 21 at 09:10 UTC), not `1797757800`.
- Expected: Save `1797757800` (Dec 20 at 09:10 UTC). Do not block an entry whose reset has been reached. Keep true overnight resets on the next day.

### lead-2 (P2) One local AGY quota form is missing from the catalog and tests

- Kind: normal use
- Where: Round 05 `handoff.md:39-51` (the catalog named by round 06); `tests/cli.rs:15166-15213`.
- Problem: The catalog covers the individual quota and the 5-hour third-party limit, but not the third-party quota with a longer wait. The contract calls for a source, the reset form, and a test for each local form.
- Reproduce: Read the last four lines of `~/.local/state/blt-loop/fc14cbbffd74533b/97838e214c/sessions/19/log`. This B247 session exited 3 before the round 06 handoff. Its final `event: result` says `Third-party quota reached. Please switch to Gemini models or upgrade your subscription to increase your limits. Resets in 160h47m1s. (response may be truncated)`. No catalog row or CLI case has this form. A CLI probe using the final JSON at `ended=2026-12-22T04:54:36Z` saved `1798494097` and started Codex.
- Expected: List this form, source, and compact reset. Keep a test that checks the same mark and next entry. The probe shows that the engine already handles it.

## Verified claims

- Gates: `cargo fmt --all -- --check`, `git diff --check`, locked offline Clippy with `-D warnings` on Linux and `x86_64-pc-windows-msvc`, Windows `cargo check` for the `blt-loop` bin, and `cargo +1.89 check --all-targets` passed. `cargo test --offline --locked --quiet` passed: 1,024 passed, 1 ignored, including the 899 CLI passes. The worktree status did not change.
- Round 05 D1: `usage_limit_reads_the_devin_reset_time` covers the reset at session end, midnight, and single-field resets. The Devin catalog and replay CLI tests passed; they check fallback, reset marks, and replay before, at, and after expiry. I read the nine source logs and their `ended` fields. The stated same-day UTC clocks are 61 to 114 seconds from the relative deadlines; the day choice keeps all nine clocks.
- Round 05 D2: The OpenCode unit test and CLI tests passed. Zero saves `1797753600` and the only entry can run again without waiting. A missing field saves `1`; a positive wait rounds up to the next second when needed.
- Round 05 D3: The quota-tail unit test and `loop_cruise_keeps_non_limit_errors_as_failed` passed. The latter feeds exit 1 for the false flag and checks two Codex calls, a `failed` stop, no `usage limit` event, and no next entry. In `src/loop/engine/driver.rs:923-1015`, only the limit path saves the usage mark.
- Round 05 D4: `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones` passed. The production scanner probe kept a Warsaw mark with no `TZDIR` files and classified Toronto with no reset. The built-in lookup does not open host zone files. `lead-1` is about the date of the allowed Warsaw form, not support for another zone.
- Catalog and CLI tests: I checked the terminal error lines or events in completed nonzero-exit logs in a scan of 643 local log paths. The scan found 96 logs for the listed forms (`C1` 14, `X1` 31, `X2` 16, `A1` 2, `A2` 2, `D1` 9, `D2` 22), plus the B247 log in `lead-2`. The six catalog CLI tests passed. Their shared assertion checks the usage event, mark, first entry once, and next entry handoff. OpenCode v2.5.1 maps, keeps, and emits `O1`; Pi #983 shows the `P1` payload, and Pi v0.50.1 `agent-loop.ts` and `print-mode.ts` show the `message_end` event and JSON output.
- Files: checked by a probe. A missing log, unreadable log, directory in place of a log, empty log, and unrelated prose all gave no limit.
- Failure during a change: checked by a probe. `loop_cruise_keeps_unread_agy_limit_when_progress_write_fails` blocked the engine write. No mark, event, or done file was saved before the failed write. Resume saved one mark and one event, then started Codex.
- Parallel work: checked by a probe. Two issues ran with `--parallel 2` and the same first agent; only the issue whose AGY session hit the limit used Codex. The other had no usage mark. The limit path does not read `main`; its new commit since the branch split does not touch the limit code.
- Repository layout: not used here, because the changed path uses a session log and a local engine mark, not Git history, submodules, nested checkouts, or renames.
- System: checked by a probe. A path over 1,000 characters gave the same Warsaw mark. Windows cross-target checks passed. Git 2.43.0 was used; Git does not read the limit fields.
- Stop or run again: checked by a probe. The Devin replay test kept the original deadline across a stop and resume. The AGY write failure test resumed an unread session and used its original deadline.
- Mutants in a temp copy: Tests caught all nine with assertion failures. They caught dropping Warsaw lookup, changing the Codex credit match, misreading AGY hours, picking the farthest Devin clock, dropping the Devin weekly match, adding a wait to an OpenCode zero, dropping Pi retry details, taking a colon followed by a false flag as a limit, and writing a timed mark for a limit with no reset. The catalog text, its missing row, and scope text need no mutant. The new AGY behavior and the Warsaw session-end fault were checked by probes.

## Not verified

- No native Windows or macOS run, case-insensitive file system, or second Git version. No live provider call; the catalog uses saved logs and source-based fixtures.
