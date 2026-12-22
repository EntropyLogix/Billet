# Audit: B249, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `da586d9b846cfa53ed25834b064d792d78bd98fd`,
diff `1f3beeb938e9`, untracked `e69de29bb2d1`. No contract notes.

## Findings

### lead-1 (P1) Non-ASCII text can crash reset parsing

- Kind: normal use
- Where: `src/loop/usage.rs:698-724,812-824`.
- Problem: The date and zone parsers slice by byte count without checking that every field is ASCII.
- Reproduce: Scan `Error: quota exceeded. Resets at 2026-12-二日.` and `Error: quota exceeded. Resets at 09:00+01:二.`. The file scanner panics at line 819 and line 719, respectively.
- Expected: Reject an unreadable reset, keep the limit, and start the next entry without a crash.

### lead-2 (P1) The reported OpenCode date is lost

- Kind: normal use
- Where: `handoff.md` row `O4`; `src/loop/usage.rs:812-859,881-897`; `tests/cli.rs:15260-15276`.
- Problem: The cited [OpenCode report](https://github.com/anomalyco/opencode/issues/59387#issuecomment-6430961246) says `You've used today's free messages. They reset at 2026/10/28 9:00.`. The catalog and test use `9:00 PM · 10/27/2026.` instead. That test does not cover the year-first date before the clock.
- Reproduce: Put the quoted text in `error.data.message`, with `statusCode: 429` as in the catalog. At `2026-10-26T08:00:00Z` with `TZ=Europe/Warsaw`, the file scanner returns a limit with no reset, not `1793174400`.
- Expected: Keep and test the actual year-first form and its reset. Keep a separate sourced row and test for the time-first form if it is real.

### lead-3 (P1) An earlier AGY limit masks the final ordinary error

- Kind: normal use
- Where: `src/loop/usage.rs:1472-1498,1832-1845`; `src/loop/engine/driver.rs:923-951`.
- Problem: An AGY final `ERROR` with a non-limit error does not stop the backward scan. An earlier limit line then overrides the final error.
- Reproduce: Scan `error: Individual quota reached. Resets in 2h23m12s.` followed by `{"event":"result","result":{"status":"ERROR","error":"Permission denied"}}`. At `1797775500` the scanner returns reset `1797784092`. The engine takes the limit path before it checks the exit code.
- Expected: The last AGY result decides. An ordinary final error follows the failure path even after an earlier quota line, while an actual final quota result still starts the next entry.

### lead-4 (P1) A spend-cap check error can start the next agent

- Kind: normal use
- Where: `src/loop/usage.rs:1236-1349`; `src/loop/engine/driver.rs:923-951`.
- Problem: A phrase that says a spend limit was hit can be matched anywhere, even in a denial or a report that the check itself failed.
- Reproduce: Scan `Error: Could not check if project spend cap exceeded: permission denied.` and `Error: Your request failed because the API key is invalid, not because you reached the spend limit.`. Both give a limit with no reset. A Codex `turn.failed` with `Could not check if project spend limit exceeded: permission denied.` does the same.
- Expected: These are plain failures. Keep fallback for real spend-limit and spend-cap messages.

### lead-5 (P1) Pi drops the provider's retry delay

- Kind: normal use
- Where: `handoff.md` rows `P1` and `P2`; `src/loop/usage.rs:961-1040,1415-1454`.
- Problem: The cited [Pi report](https://github.com/earendil-works/pi/issues/983) shows a Google quota error with `retryDelay: "36s"` inside JSON encoded in the outer error message. Neither Pi fixture gives a wait. The scanner does not read the structured delay.
- Reproduce: Put the report's nested `Error: {"error":{"message":"...","code":429,"status":"Too Many Requests"}}` in a Pi `message_end` assistant error. Use `You exceeded your current quota, please check your plan and billing details` and Google `RetryInfo` with `retryDelay: "36s"` inside the encoded message. At `1797775500` the file scanner finds a limit but no reset. The `429: {...}` form with the same details also loses the wait.
- Expected: List the reported form and use a file-to-engine test to show that it starts the next agent with reset `1797775536`.

### lead-6 (P1) Clock resets need Unix zone files

- Kind: rare system
- Where: `src/loop/usage.rs:550-590,896-912,1820-1824`; `README.md:26,51-53`.
- Problem: A named zone needs `/usr/share/zoneinfo` or `TZDIR`. With no `TZ`, the local zone needs `/etc/localtime`. There is no native Windows path for either, though Billet supports Windows.
- Reproduce: At `2026-12-20T08:00:00Z` with `TZ=Europe/Warsaw`, probe the Claude named clock, Codex `Try again at 9:10 AM.`, and OpenCode `They reset at 21:00.`. With host zone data, the file scanner returns `1797757800`, `1797754200`, and `1797796800`. With `TZDIR` set to an empty dir, all three still classify as limits but lose their reset.
- Expected: Read named and local clock resets on supported hosts, including a normal Windows setup without Unix zone files.

### lead-7 (P1) Clock-only resets can move to the wrong day

- Kind: normal use
- Where: `src/loop/usage.rs:597-620,934-938`; Codex `format_retry_timestamp`.
- Problem: When a clock-only reading maps to a time before the scan, the code adds a day. That can skip a second match in the repeated hour. It also moves a same-day Codex message into tomorrow if the engine reads it just after the reset.
- Reproduce: At `2026-11-01T05:55:00Z`, scan `You've hit your 5-hour limit · resets 1:50am (America/New_York)`. The next `1:50am` is `1793515800`; the scanner gives `1793602200`. Read a Codex `Try again at 9:10 AM.` message from Dec 20 at `2026-12-20T08:11:00Z` in Warsaw. It marks the next day, `1797840600`, though the provider prints a clock without a date only for a reset on the day of the message.
- Expected: Use the next real match in a repeated hour. Do not turn a Codex reset already passed on the message day into a new wait until tomorrow.

### lead-8 (P2) More catalog rows do not match their sources

- Kind: normal use
- Where: `handoff.md` rows `C5`, `X3`-`X7`, `X9`; `tests/cli.rs:15094,15130-15184`.
- Problem: Some examples point only to older Billet fixtures or audit text. Other examples change or omit real Codex templates from the cited source, and their engine tests copy the catalog.
- Reproduce: Read [the cited Codex source](https://github.com/openai/codex/blob/896e6a6ae9598853d033d4287d74fb355c984bfb/codex-rs/protocol/src/error.rs#L924-L1052). `X3` uses `codex`, which the source excludes from the named-limit form; the real template has a retry suffix that can give a clock. `X4` and `X5` do not match the upgrade text at that revision. The source has two spend-cap messages but `X7` lists only the owner's form. `C5` and `X9` cite prior Billet material only; the `lead-3` reference in `X6` is not a source for the listed provider texts.
- Expected: Tie real templates to a log or an exact public source, show their reset forms, and test them through the engine. Mark Billet-only test strings as such.

## Verified claims

- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, and the same Clippy check for `x86_64-pc-windows-msvc` passed. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed: 1018 passed, 1 ignored. `git diff --check` passed.
- D1: The production file scanner on the four cited B247 logs `06`, `07`, `17`, and `18` gives `1797784092`, `1797784079`, `1797793008`, and `1797793005` at `1797775500`. The AGY tests assert one call, the next agent, the mark, and the negative result cases. A successful final result blocks an earlier limit in the probe; a failed final result with a plain error does not (`lead-3`).
- D2: The zone and reset unit tests cover named zones, normal summer and winter times, compact durations, local clock and date forms, unknown zones, and past explicit dates. The file probes confirm normal Claude, Codex, and OpenCode clock marks and Devin's `14:16 UTC` mark `1797776160`. Missing forms and time context are in `lead-2`, `lead-5`, `lead-6`, and `lead-7`.
- D3: The exact round-01 spend-limit permission example is an engine failure case. The Codex catalog engine test includes the spend-cap and spend-limit positives. The direct probes find false positives for related phrases (`lead-4`).
- D4/D5: The table covers six agents. `assert_cruise_limit_case` checks the next agent, no retry, and the saved mark; the group tests invoke it for the listed fixtures. The plain OpenCode Go log gives a limit and the OpenCode `401` JSON gives no limit in the file scanner. Source and fixture gaps are in `lead-2`, `lead-5`, and `lead-8`.
- Mutants in a temp copy all fail with exit `101` from a test assertion. D1: taking every AGY final error as a limit fails `loop_cruise_keeps_non_limit_errors_as_failed`. D2: preferring the local zone over the named zone fails `loop_cruise_handles_claude_usage_limit_catalog` (`1797761400` instead of `1797757800`). D3: dropping the personalized spend-cap form fails `loop_cruise_handles_codex_usage_limit_catalog` (`cat-codex-x7-cap`). D5: skipping plain OpenCode Go in the file scan fails `loop_cruise_handles_opencode_usage_limit_catalog` (`cat-opencode-o2-go-plain`). No mutant for D4 or the checks: these are source and gate points. The new cases in the findings have direct probes or source comparisons.

## Not verified

- No native Windows or macOS runtime, and no paid agent calls. The file probes ran on Linux; the no-zone-data probe uses an empty `TZDIR`. The OpenCode and Pi probes use public error text in the relevant JSON log shape, not a new live capture.
