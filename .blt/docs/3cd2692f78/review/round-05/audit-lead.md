# Audit: B249, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `da586d9b846cfa53ed25834b064d792d78bd98fd`,
diff `3743f8cdb571`, untracked `e69de29bb2d1`. No contract notes.

## Findings

### lead-1 (P1) A Devin reset at session end moves to the next day

- Kind: normal use
- Where: `src/loop/usage.rs:185-248`, `src/loop/session/worker.rs:138`.
- Problem: The parser always chooses a future day for the clock in the Devin `D1` form. If a short wait ends as the worker saves `ended`, the limit lasts a day more. The parser has both a short wait and a clock, but uses only the clock to pick the day.
- Reproduce: In a test run, make Devin exit 1 with the catalog `D1` message and `Your limit will reset in 1 second (at 14:21 UTC).` Save `ended=2026-12-20T14:21:00Z`. The run saves `1797862860` (Dec 21 at 14:21 UTC) and uses Claude instead of an entry already free to run.
- Expected: Save `1797776460` (Dec 20 at 14:21 UTC). Do not start a new day of waiting. Keep the true next-day deadline when a short wait crosses midnight.

### lead-2 (P1) A zero OpenCode wait blocks the entry for the round

- Kind: normal use
- Where: `src/loop/usage.rs:780-787,912-925`, `src/loop/engine/driver.rs:932-936`.
- Problem: The `O1` reset field accepts zero in the [OpenCode schema](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/schema/src/session-error.ts#L6-L14). Billet drops zero as if the field were absent, then saves a round-long block.
- Reproduce: At `2026-12-20T14:05:00Z`, make OpenCode exit 1 with `{"type":"error","error":{"type":"provider.rate-limit","message":"Rate limit exceeded","status":429,"retryAfterMs":0}}`. The run saves `=1` and starts Claude.
- Expected: Save `1797775500`, which has already been reached. The entry must not stay blocked. A missing wait still gives `=1`.

### lead-3 (P1) A false quota flag overrides the real failure

- Kind: normal use
- Where: `src/loop/usage.rs:1083-1101,1136-1144`.
- Problem: The check for the end of a limit statement accepts a colon without reading what follows it. A quota flag set to `false` can hide a permission failure.
- Reproduce: Make Codex exit 1 with `{"type":"turn.failed","error":{"message":"Quota exceeded: false; startup failed: permission denied."}}`. The run reports `usage limit`, saves `=1`, and starts Claude.
- Expected: The run stops as `failed` without a limit mark or a run of the next entry. Real quota notices keep their limit behavior.

### lead-4 (P2) The change adds resets for named zones outside the contract

- Kind: normal use
- Where: `src/loop/usage.rs:592-615,724-746`; B249 scope and `B253`.
- Problem: The new named clock parser reads any installed zone file, not only the zone in the catalog. The same out-of-scope form gets a timed mark on Linux and no deadline on a host without the file.
- Reproduce: Scan `You've hit your 5-hour limit · resets 10:10am (America/Toronto)` with `ended=2026-12-20T08:00:00Z`. With `TZDIR=/usr/share/zoneinfo` it returns `1797779400`; with `TZDIR` set to an absent directory it returns a limit with no deadline. The base code did not parse this named clock.
- Expected: Add only the named reset in `C1` (`Europe/Warsaw`). Keep other named resets in the one proposal, not in this change. Do not remove limit detection that already worked.

## Verified claims

- Gates: `cargo fmt --all -- --check`, `git diff --check`, locked offline Clippy with `-D warnings` on the host and `x86_64-pc-windows-msvc`, `cargo check` for the Windows `blt-loop` bin and `cargo +1.89 check --all-targets` passed. `cargo test --offline --locked --quiet` passed: 1,023 passed, 1 ignored. The code worktree did not change.
- Round 04 D1 and D2: `loop_cruise_replays_unread_devin_limit_with_original_deadline` checks replay before, at, and after expiry plus the no-wait case. `usage_limit_reads_the_devin_reset_time` and the Devin CLI test check duration-only, clock-only, trace text, a true midnight rollover, and the cited `1797776460` mark. The new session-end case is `lead-1`.
- Round 04 D3 and D4: `loop_cruise_keeps_non_limit_errors_as_failed` checks exit, retry count, and no next entry for the old failed check and other plain failures. `loop_cruise_keeps_unread_agy_limit_when_progress_write_fails` checks no done file, mark, or event on the failed write, then one mark and event and a Codex handoff after resume. The new false flag case is `lead-3`.
- Round 04 D5 and catalog: The scan checked all 33 cited paths and found 96 completed limit logs in 639 local logs. Counts: `C1` 14, `X1` 31, `X2` 16, `A1` 2, `A2` 2, `D1` 9, `D2` 22. The production scanner matched all 96 with the source reset or no reset. A wider check of terminal error fields found no other local form. The OpenCode v2.5.1 source maps, keeps and logs `O1`; Pi #983 supplies the double-encoded error, and Pi v0.50.1 prints its events in JSON mode. The separate Pi regression fixtures are not catalog forms.
- Catalog CLI tests: Each of the six `loop_cruise_handles_*_usage_limit_catalog` tests uses `assert_cruise_limit_case`, which checks a saved mark, one first entry call, no failure retry, and the next entry handoff. `A1`, both versions of `A2`, `C1`, `X1`, `X2`, `D1`, `D2`, `O1`, and `P1` have cases. `lead-2` is a missed reset case of `O1`, not a new form.
- Files: checked by a probe. Missing, mode-000, directory in place of a log, empty, and unrelated prose all gave no limit.
- Failure mid-change: checked by a probe. The blocked `engine.loop-tmp` test passed, including the resume.
- Parallel work: checked by a probe. With `--parallel 2` and the same first setting on two issues, only the issue with an AGY limit switched to Codex. The other finished with AGY and no limit mark. The limit path does not read `main`.
- Repository layout: not used here, because the changed limit path reads a session log and writes its own engine mark, not Git history, submodules, nested checkouts, or renames.
- Systems: checked by a probe. Warsaw gave the same reset without host zone files, including a path over 1,000 characters. Separate case-sensitive paths kept separate results. Windows cross-target checks passed. Git 2.43.0 was used; Git does not read the limit fields.
- Stop or run again: checked by a probe. A saved AGY log kept the same mark before and after expiry. The Devin replay and AGY write failure tests check the driver after a stop. `lead-1` uses the session end, not the later resume time.
- Mutants in a temp copy: Tests caught all seven with assertion failures. The four handoff mutants were dropping an expired mark, ignoring the Devin clock, ignoring the statement tail, and marking the session done before saving its limit. The full-round mutants rejected Codex `turn.failed`, rounded OpenCode waits down, and took HTTP `529` as a limit. The catalog and scope text need no mutant; the out-of-scope zone behavior was checked by a probe.

## Not verified

- No native Windows or macOS run, case-insensitive file system, or second Git version. No live provider call; the two documented forms use source-based fixtures.
