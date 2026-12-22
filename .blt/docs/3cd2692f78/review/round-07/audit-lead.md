# Audit: B249, round 07 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD `da586d9b846cfa53ed25834b064d792d78bd98fd`,
diff `881f9f79b755`, untracked `e69de29bb2d1` (the `Code:` line of
`blt-loop audit B249`). The handoff has no contract notes, and the
contract names none.

## Findings

None.

## Verified claims

- Gates: in the worktree, `cargo fmt --all -- --check`, `git diff --check`,
  `cargo clippy --offline --locked --all-targets --quiet -- -D warnings` and
  `cargo test --offline --locked --quiet` passed (exit 0): 14 + 88 + 900
  (1 ignored) + 23 tests, 0 failed. The worktree status did not change.
- Round 06 D1 (`lead-1`): `src/loop/usage.rs:623` now takes a Warsaw
  candidate with `reset >= recorded_at`. `usage_limit_reads_warsaw_clocks_and_rejects_unknown_zones`
  and `loop_cruise_does_not_block_claude_when_reset_matches_session_end`
  passed. I read the CLI test: it checks `ended=2026-12-20T09:10:00Z`, mark
  `1797757800`, no `waits until`, 2 Claude dev calls and 0 Codex calls.
  A probe on `usage_limit` with a real `info` file gave: end 09:09:59Z and
  09:10:00Z give `1797757800`; end 09:10:01Z gives the next day
  `1797844200`; CEST end `2026-07-15T08:10:00Z` gives `1784103000`; the DST
  fallback day `2026-10-25T00:10:00Z` gives `1792919400` (09:10 UTC, 10:10
  CET). In all 14 local `C1` logs, the reset clock is 2 minutes to 5 hours
  after `ended`, so normal use is far from the boundary.
- Round 06 D2 (`lead-2`) and the navigator note of 07:43:05: I read the tail
  and `info` of B247 sessions 19, 21 and 22. All exit 3 and end with the
  `Third-party quota reached ... Resets in <duration>.` final result. The
  catalog row `A3` gives the three paths, `ended` times and reset form. The
  two CLI cases match the logs; `date -u` math gives `1798494097` (session 19)
  and `1798494098` (session 22), the marks in the test.
  `loop_cruise_handles_agy_usage_limit_catalog` passed.
- Local log scan: I read the tails of all 102 nonzero-exit session logs under
  `~/.local/state/blt-loop/*/*/sessions/*/log`. Every tail that names a rate
  limit, quota, credits, `429` or `RESOURCE_EXHAUSTED` has a catalog form;
  no other form. The only nonzero exits after 2026-12-22T04:00Z are the three
  `A3` sessions.
- Plain failure stays `failed`: `loop_cruise_keeps_non_limit_errors_as_failed`
  passed. A probe gave no limit for `error: failed to read quota.json`,
  `Error: could not update rate limit config`, `error: the usage cap setting is invalid`,
  an AGY error result about a `quota reached flag file`, and
  `error: Third-party quota reached is a test name ...`.
- Contract points, rest: catalog rows `C1`, `X1`, `X2`, `A1`-`A3`, `D1`,
  `D2`, `O1`, `P1` each have a source, reset form and a named test; all six
  catalog CLI tests passed.
- Files: checked by a probe. Missing log, mode-000 log, directory in place of
  the log, empty log and a non-tool binary log all gave no limit. An `A3` log
  without `info` used the file time.
- Failure during a change: checked by a probe.
  `loop_cruise_keeps_unread_agy_limit_when_progress_write_fails` passed in
  the full suite (no mark, event or done file on the failed write; one mark
  and a Codex handoff after resume). A log cut in the middle of the final
  AGY JSON line gave no limit; this is not a catalog form (the agent writes
  the full line before exit 3), so no finding.
- Parallel work: checked by a probe. `main` moved 6 commits since the branch
  point (to `9f2aa99`), with changes in `src/loop/engine/driver.rs`. In a
  temporary clone, the branch diff applied cleanly on `main`, and the full
  suite passed there (14 + 89 + 922 (1 ignored) + 23, 0 failed, including my
  probe test).
- Repository layout: not used here, because the limit path reads a session
  log and its `info` file and writes an engine mark, not Git history,
  submodules, nested checkouts or renames.
- System: checked by a probe. An `A3` log at a path of 1,238 characters gave
  the same mark `1798494098`. Warsaw uses the built-in rule, not host zone
  files. No other OS or case-insensitive file system was run.
- Stop or run again: checked by a probe. The Devin replay and AGY write
  failure tests in the full suite resume a stopped run with the original
  deadline. The round 07 change is a pure function of the saved `ended`
  time, so a rerun gives the same mark.
- Mutants in a temporary copy (CLI test binary rebuilt for the copy; checked
  that it calls the copy's `blt-loop`): tests caught all 11 with failures,
  not build errors:
  - M1 `>=` back to `>` in the Warsaw day choice: unit and CLI tests.
  - M2 drop the `third-party ` subject (`A3` only): AGY catalog.
  - M3 read at most two hour digits (`160h`): AGY catalog.
  - M4 any text after a limit phrase is a limit: non-limit failure test.
  - M5 driver saves `1` for every reset: AGY and Devin catalogs.
  - M6 drop `is out of credits` (`X1`, `X2`): Codex catalog.
  - M7 drop the Devin weekly phrase (`D2`): Devin catalog.
  - M8 ignore the Devin UTC clock (`D1`): Devin catalog and unit test.
  - M9 OpenCode `retryAfterMs` of zero ignored: zero-wait CLI test.
  - M10 Pi `retryDelay` key not read: Pi catalog.
  - M11 no Warsaw zone (`C1`): Claude catalog.
  The catalog text and scope need no mutant.

## Not verified

- No native Windows or macOS run, case-insensitive file system or second Git
  version; no live provider call. A Claude message whose shown minute is
  before the true reset, at a session that ends after the shown minute,
  moves to the next day (probe: end 09:10:01Z). No local log shows this;
  a log with `ended` after the shown reset would confirm it.
