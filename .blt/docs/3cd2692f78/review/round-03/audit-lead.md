# Audit: B249, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `da586d9b846cfa53ed25834b064d792d78bd98fd`,
diff `16f7740a908b`, untracked `e69de29bb2d1`. No contract notes.

## Findings

### lead-1 (P1) Claude Code's documented limit lines can end as failures

- Kind: normal use
- Where: `src/loop/usage.rs:1353-1498,1842-1850,1887-1975`; Claude catalog rows `C1-C5`.
- Problem: The plain log parser misses terminal forms from the [Claude Code error reference](https://code.claude.com/docs/en/errors#usage-limits). It can drop a real limit before it looks for a reset.
- Reproduce: Write each documented line to its own log and scan it with `usage::usage_limit`. These all returned `None`: `Credit balance too low · Add funds: https://platform.claude.com/settings/billing`, `Usage credits ran out before the response was finished.`, `You've hit your individual spend limit · ask your admin for a higher limit`, `You've hit your team's shared budget · ask your admin to raise it at https://claude.ai/admin-settings/usage`, `API Error: Request rejected (429) · this may be a temporary capacity issue. If it persists, check https://status.claude.com.`, and `API Error: Server is temporarily limiting requests (not your usage limit)`. The documented gateway lines `spend limit reached (daily; resets 2026-08-09 00:00 UTC)` and `This request exceeds your group's budget. Ask your organization's admins to raise it, or try again after it resets on November 1 at 00:00 UTC.` also returned `None`. The longer `Credit balance is too low` line worked.
- Expected: Start the next entry for these terminal quota, credit, cap and rate-limit lines. Save the gateway resets at `1786233600` when read on Aug 8 and `1793491200` when read on Oct 26, 2026. Keep `spend limit unavailable` as a failure.

### lead-2 (P1) OpenCode's typed limit errors can end as failures

- Kind: normal use
- Where: `src/loop/session/process.rs:214-225`; `src/loop/usage.rs:1625-1686,1775-1795,1224-1259`; OpenCode catalog rows `O1-O5`.
- Problem: The scanner does not read the `error.type`, numeric `error.status` or `error.retryAfterMs` forms used by current OpenCode. The catalog tests only use its older error shape or plain text. New messages without familiar words can take the ordinary failure path.
- Reproduce: OpenCode [v2.5.1 maps rate limits to `provider.rate-limit`](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/session/to-session-error.ts#L43-L67), [keeps `status` and `retryAfterMs`](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/core/src/session/to-session-error.ts#L159-L168), and [emits the error object in JSON mode](https://github.com/anomalyco/opencode/blob/v2.5.1/packages/cli/src/run/noninteractive.ts#L466-L470). Put `This request would exceed your organization's rate limit of 40,000 input tokens per minute.` ([Anthropic example](https://docs.litellm.ai/docs/errors/anthropic/rate-limit-error)) in `error.message` on a JSONL `type: error` event with `error.type: provider.rate-limit`. The file scanner returned `None` both with and without `status: 429, retryAfterMs: 36000`. It also returned `None` for [`provider.go-active` with the exact Go-active message](https://github.com/anomalyco/opencode/blob/3a1a03ba9ef4f11924cddf16646153405b21a932/packages/core/src/session/to-session-error.ts#L74-L85), which that source emits for a free-model quota refusal.
- Expected: Recognize these typed limit errors and start the next entry. At `1797753600`, save `1797753636` when the error carries `retryAfterMs: 36000`. Do not turn a Go subscription access failure into a limit.

### lead-3 (P1) Pi drops the retry delay in the reported error shape

- Kind: normal use
- Where: `src/loop/usage.rs:1224-1259,1283-1308`; `tests/cli.rs:15364-15374`; `handoff.md` row `P3`.
- Problem: The new test puts Google's quota JSON directly after `429:`. In [Pi #983](https://github.com/earendil-works/pi/issues/983) it is a JSON string inside the outer provider `error.message`. The scan only reads that field as text, so it does not find `details[].retryDelay` inside the string.
- Reproduce: Wrap the report's `Error: {"error":{"message":"<encoded Google JSON>","code":429,"status":"Too Many Requests"}}` in a Pi `message_end` assistant error. The inner JSON has the quota message and Google `RetryInfo` with `retryDelay: "36s"`. At `1797775500`, the production file scanner returned a limit with no reset. The baseline `429: {...}` form returned `1797775536`.
- Expected: The exact reported form starts the next agent and saves `1797775536`; the direct and no-wait cases still work.

### lead-4 (P1) Claude's weekly and date-only reset times are lost

- Kind: normal use
- Where: `src/loop/usage.rs:921-968,1127-1219`.
- Problem: The reset parser needs a clock. It does not read the weekday in the normal weekly form or the midnight UTC rule for a gateway cap with only a date.
- Reproduce: Scan the [weekly example](https://code.claude.com/docs/en/errors#youve-hit-your-session-limit), `You've hit your weekly limit · resets Mon 12:00am`, in `Europe/Warsaw` at `2026-10-25T08:00:00Z`. Scan the [gateway example](https://code.claude.com/docs/en/errors#spend-limit-reached), `spend limit reached · resets Dec 1`, at `2026-10-26T08:00:00Z` in the same zone. Both returned a limit with no reset.
- Expected: Start the next entry in both cases, with marks `1792969200` and `1796083200`, respectively. Do not use local midnight for the gateway date.

### lead-5 (P1) OpenCode loses a reported local date and clock

- Kind: normal use
- Where: `src/loop/usage.rs:774-841,921-968,1151-1158`; `handoff.md` row `O4`.
- Problem: The month-first date parser does not read the punctuation in another provider form from the same OpenCode report thread. A clock with dotted `p.m.` is also read as a morning clock if parsed alone.
- Reproduce: Use [comment `6457478242`](https://github.com/anomalyco/opencode/issues/59387#issuecomment-6457478242)'s `You've used today's free messages. They reset at Oct 28. 2026, 8:00 p.m.` in `error.data.message`, with `statusCode: 429`. In `Europe/Warsaw` at `2026-10-26T08:00:00Z`, the scanner returned a limit with no reset. The year-first form, comma date `Oct 28, 2026, 12:59AM`, and time-first US and day-first forms from the thread did give times.
- Expected: List and test the dotted form. It starts the next entry and saves `1793214000`, the evening mark, not a morning mark.

### lead-6 (P1) Named zones on hosts without Unix zone data are limited to four

- Kind: normal use
- Where: `src/loop/usage.rs:625-634,687-735,844-855`; round-02 D6.
- Problem: The native Windows path is only for a clock with no named zone. For a named clock on a host without Unix zone files the code still only knows four IANA names. Claude emits other real zone names.
- Reproduce: Scan [Claude Code #104365](https://github.com/anthropics/claude-code/issues/104365)'s `You've hit your weekly limit · resets Oct 25 at 4pm (America/Toronto)` at `2026-10-23T08:00:00Z`, and [#106505](https://github.com/anthropics/claude-code/issues/106505)'s `You've hit your weekly limit · resets 1am (America/Denver)` at `2026-11-01T06:55:00Z`. On Linux with host zone files they return `1792958400` and `1793516400`. With an empty `TZDIR`, both still show a limit but lose the reset. `America/Chicago` in the normal 5-hour pattern does the same. The standalone Warsaw fallback works.
- Expected: Save the same reset for real messages that name these zones on a normal Windows setup without Unix zone files. An unknown zone must still give no reset.

### lead-7 (P1) Reading a saved limit again can start a new wait

- Kind: normal use
- Where: `src/loop/usage.rs:1127-1219,1330-1350,2113-2133`; `src/loop/engine/driver.rs:787-791,923-949`; round-02 D7.
- Problem: The file scanner bases the calendar day and relative wait on the time it scans the log, not the time of the report. A run resumed before its finished session is marked done can read yesterday's quota as a new limit. The same-day Codex fix does not cover a restart on the next day.
- Reproduce: Set the log time to `2026-12-20T08:00:00Z`. In `Europe/Warsaw`, scan the Codex final `You’ve hit your usage limit. Try again at 9:10 AM.` and AGY `error: Individual quota reached. Resets in 2h23m12s.` at that time. The marks are `1797754200` and `1797762192`. Scan the same files at `2026-12-21T08:00:00Z`; the marks become `1797840600` and `1797848592`. The latter also moved later when scanned again on the same day.
- Expected: Reading a finished log later must not move its reset. Keep the original mark if it is still in the future and do not start a fresh wait for a reset that has passed.

### lead-8 (P1) Claude's service overload is taken as user or model quota

- Kind: normal use
- Where: `src/loop/usage.rs:1544-1597,1625-1656,1842-1850`; `tests/cli.rs:15087`; `handoff.md` row `C3`.
- Problem: The catalog tells the engine to take the limit path on HTTP 529. [Claude Code's error reference](https://code.claude.com/docs/en/errors#api-error-repeated-529-overloaded-errors) says this is a service-wide failure after internal retries, not a usage limit. Pi's 529 already stays a failure.
- Reproduce: Write the documented `API Error: Repeated 529 Overloaded errors. The API is at capacity — this is usually temporary. Try again in a moment. If it persists, check https://status.claude.com.` to a log. It returns a limit with no reset, as does `API Error: 529 Overloaded`. The engine's limit branch runs before the nonzero exit check.
- Expected: A service overload with no quota or rate-limit evidence stays on the ordinary failure path. The 429 quota and rate-limit cases still start the next entry.

### lead-9 (P1) A quota check or denial can be taken as a limit

- Kind: normal use
- Where: `src/loop/usage.rs:1536-1617,1657-1664`.
- Problem: Round 02's spend-cap check and denial examples are fixed. The same wording with quota still matches a substring in an ordinary error.
- Reproduce: Scan `Error: Could not check if quota exceeded: permission denied.` and a Codex `turn.failed` with `Your request failed because the API key is invalid, not because quota exceeded.`. Both return a limit with no reset. The analogous spend check and a plain invalid-key error return `None`.
- Expected: These are check and credential failures, not notices that a quota has been hit. Keep both on the failure path.

### lead-10 (P2) Some catalog sources and tests still do not match

- Kind: normal use
- Where: `handoff.md` rows `C2`, `X7-X10`, `O2`, `O4`; `tests/cli.rs:15146-15180,15246-15279`; round-02 D8.
- Problem: The promised exact Codex workspace member spend-cap case is missing. OpenCode's date and Go entries do not point to the exact templates the tests use. A message labeled Billet-only is in public provider source.
- Reproduce: [Codex `error.rs:958-968`](https://github.com/openai/codex/blob/896e6a6ae9598853d033d4287d74fb355c984bfb/codex-rs/protocol/src/error.rs#L958-L968) has both owner and member spend-cap forms. The scanner accepts the member form, but neither the catalog nor the test has it. [OpenCode comment `6430961246`](https://github.com/anomalyco/opencode/issues/59387#issuecomment-6430961246) has the same year-first example as #59455, not the `9:00 PM · 10/27/2026.` fixture attributed to it. [Comment `6460193204`](https://github.com/anomalyco/opencode/issues/59387#issuecomment-6460193204) gives an exact time-first example. [OpenCode source](https://github.com/anomalyco/opencode/blob/3a1a03ba9ef4f11924cddf16646153405b21a932/packages/core/src/session/to-session-error.ts#L188-L201) gives the longer Go template and sources the model-spend message from `X9` as OpenCode, not Codex. The [Claude API error reference](https://platform.claude.com/docs/en/api/errors) also gives a public source for the 429 error kind in `C2`.
- Expected: List the real templates with exact sources and the log shapes in which the CLI emits them. Run each through an engine test that checks fallback and any reset. Keep Billet-only fixtures separate.

## Verified claims

- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, the same Clippy gate for `x86_64-pc-windows-msvc`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, `cargo check --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop`, and `git diff --check` all exited `0`.
- Round 02 D1-D4: The two malformed non-ASCII field cases from the decision kept a limit and did not crash. A valid numeric offset and ISO date with a numeric offset worked. The reported year-first OpenCode case saved `1793174400`; the past explicit date case has a mark of `1` in the engine test. B247 sessions `06`, `07`, `17`, and `18` gave `1797784092`, `1797784079`, `1797793008`, and `1797793005` at `1797775500`. An AGY ordinary or successful final result blocked an earlier quota line. The old plain and JSON spend-check cases no longer matched; the Codex catalog still checks the direct positives. `lead-9` shows the remaining quota case.
- Round 02 D5-D7: The simplified Pi error carries the 36-second wait; the reported shape does not (`lead-3`). The empty-zone-dir probe kept Warsaw's named and local resets and did not guess an unknown zone (`lead-6` gives other real names). The fall-back hour produced `1793515800`; a late same-day Codex scan did not start a new wait (`lead-7` gives the later replay). With `TZ` unset on this Linux host, the Codex clock used `/etc/localtime`.
- Round 02 D8: Read all six agent catalog groups and `assert_cruise_limit_case` in `tests/cli.rs:14986-15049`. That helper asserts a limit, no same-entry retry, a next-entry handoff, and the saved mark; the failure group checks `failed` and no next-entry call. The test suite passed. The source and case gaps are in the findings. Local logs also confirm the Claude 5-hour, Codex credits, AGY quota, and Devin free-model and weekly-quota forms. The Devin public report `code-yeongyu/senpi#2660` matches the free-model text.
- Mutants in a temp copy: dropping the plain OpenCode Go match failed `loop_cruise_handles_opencode_usage_limit_catalog`; suppressing the driver limit result failed `loop_cruise_uses_the_next_agent_after_an_agy_usage_limit`; filtering out the next 36 seconds failed `loop_cruise_handles_pi_usage_limit_catalog` with mark `1` instead of `1797775536`; treating any final AGY error as a limit failed `loop_cruise_keeps_non_limit_errors_as_failed`. Each exited `101` on its test assertion. This checks recognition, fallback, reset storage, and plain failure. No mutant for catalog text or gate commands. The added failing cases have direct file probes; these are not claims that tests cover them.
- Files: checked by a probe. The production scanner returned no limit for a missing file, a mode-000 file, an empty file, and an ordinary file of prose not made by the tool.
- A tool failing in the middle of a change: not used here, because the changed scanner makes no writes and the engine write path is unchanged. The forced unreadable-log probe returned no result.
- Parallel work: checked by a probe with two processes reading different logs at the same time; each kept its own reset. Changes to `main` and other issue state are not inputs to this scanner.
- Repository shapes: not used here, because the scanner does not open a repository or read Git state.
- Systems: checked by a probe with and without Unix zone data (`lead-6`) and by the Windows target gates. Git versions do not affect the parser; case-folding file systems and long paths were not needed to reproduce the zone fault.
- Stop or run again: checked by a probe that reads the same finished logs at different times (`lead-7`).
- Probe method: a small Rust binary compiled the worktree `clock.rs` and `usage.rs` and called `usage::usage_limit` on files with `BLT_LOOP_TEST_NOW`, `TZ`, and, where noted, `TZDIR` set. Scratch files and mutant copies were removed. `git status --short` still showed only the original three modified code files and the B249 handoff in the issue worktree.

## Not verified

- No native Windows or macOS run or live paid model call. The OpenCode and Pi JSONL probes use public error data in the agent log shape, not a new live capture.
- The synthetic ISO `Z` form `Resets at 2026-12-28T09:00Z.` lost its reset; no cited agent log uses that form. No rework item relies on it.
