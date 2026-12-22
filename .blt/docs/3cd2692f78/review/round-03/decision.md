# Decision: B249, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Read the documented Claude Code limit lines

- Change: Add the exact terminal Claude Code quota, credit, rate and spend limit forms in `lead-1` to the catalog and take the limit path for them. Read the dated gateway notices. Do not take that path for `spend limit unavailable`.
- Where: `src/loop/usage.rs`, Claude engine tests in `tests/cli.rs`, and B249 documents.
- Done when: Each exact line in `lead-1` starts the next entry. At the stated test times, the two gateway lines save `1786233600` and `1793491200`. The unrelated gateway error stays `failed`.

### D2 (P1) Read OpenCode's typed limit errors

- Change: Read the OpenCode CLI JSON errors in `lead-2` as limits and keep the wait when `retryAfterMs` is present. Do not use the same path for `provider.go-access`.
- Where: `src/loop/usage.rs`, OpenCode engine tests in `tests/cli.rs`, and B249 documents.
- Done when: The released `provider.rate-limit` example and the sourced Go-active quota form start the next entry. At `1797753600`, the example with a 36-second wait saves `1797753636`. The old JSON and plain forms still work, and an ordinary Go access error stays `failed`.

### D3 (P1) Keep the Pi delay through both JSON layers

- Change: Read the structured delay in the string-valued `error.message` of `lead-3`. Document that shape as well as the simpler variant.
- Where: `src/loop/usage.rs`, Pi engine tests in `tests/cli.rs`, and B249 documents.
- Done when: The reconstructed report shape and the existing direct JSON form both start the next entry and save `1797775536` at `1797775500`. No-wait limits and ordinary Pi errors keep their current behavior.

### D4 (P1) Keep Claude's weekly and gateway reset times

- Change: Read the weekday and the date-only gateway forms in `lead-4`, using local time for the weekly clock and midnight UTC for the gateway date.
- Where: `src/loop/usage.rs`, Claude engine tests in `tests/cli.rs`, and B249 documents.
- Done when: The two documented forms start the next entry with marks `1792969200` and `1796083200` under the conditions in `lead-4`.

### D5 (P1) Read the dotted OpenCode date and clock

- Change: Read and list the reported `Oct 28. 2026, 8:00 p.m.` form without losing the date or the afternoon marker.
- Where: `src/loop/usage.rs`, OpenCode engine tests in `tests/cli.rs`, and B249 documents.
- Done when: The exact `lead-5` case reaches the next entry and saves `1793214000`. Keep the results for the year-first, comma-date, time-first and past-date cases.

### D6 (P1) Read common named zones without Unix zone files

- Change: Keep the reset for named clocks on supported hosts without Unix zone data. Include the real named zones in `lead-6`, not just Warsaw.
- Where: `src/loop/usage.rs` and zone and engine tests.
- Done when: The Toronto and Denver reports save `1792958400` and `1793516400` with and without Unix zone files; Chicago gives the same result too. Exercise the Windows name path where it differs from Linux. An unknown zone does not produce a guessed reset.

### D7 (P1) Do not extend a limit when resuming a run

- Change: Keep the same deadline when reading a finished log again. A past deadline must not start a new wait on the same day or a later day.
- Where: Limit reset parsing and the finished-session path in `src/loop/engine/driver.rs`; resume tests.
- Done when: The Codex and AGY logs in `lead-7` retain their original deadlines `1797754200` and `1797762192` on a replay before expiry and do not get a fresh mark after expiry. Fresh future resets and fallback still work.

### D8 (P1) Keep service overload on the failure path

- Change: Do not treat a Claude HTTP 529 service overload as a quota or rate limit when it has no quota or rate-limit evidence.
- Where: `src/loop/usage.rs`, Claude limits and failure tests in `tests/cli.rs`, and B249 documents.
- Done when: Both forms in `lead-8` with a nonzero exit stay `failed` and do not start the next entry as a limit. Claude 429 limit cases still start it, and Pi 529 stays a failure.

### D9 (P1) Keep quota checks and denials on the failure path

- Change: Do not take the presence of quota words in a check failure or denial as proof that the agent hit its quota.
- Where: `src/loop/usage.rs` and ordinary failure tests in `tests/cli.rs`.
- Done when: The plain and JSON examples in `lead-9` both stay `failed`, with no fallback, while direct quota and rate-limit notices still start the next entry.

### D10 (P2) Match the catalog and tests to the sources

- Change: Correct the source and test gaps in `lead-10`. Keep the Codex owner and member spend-cap forms distinct. Use the exact OpenCode time-first and Go forms and list the agent that emits each message. Mark Billet-only fixtures as such.
- Where: B249 documents and the catalog engine tests in `tests/cli.rs`.
- Done when: Each source can be checked against the message and its log shape, and each listed real form has an engine test that checks the next entry and any stated reset. The README gates pass.

## Rejected points

None.

## Decided by the person

No contract or scope change. The navigator's round 03 note calls for normal use faults within the existing contract. The items apply the existing points on real messages, reset times, plain failures, and proof.

## Sources

- `blt show B249` and round-02 `decision.md`
- Round-03 `handoff.md`
- Round-03 `audit-lead.md` (`lead-1` to `lead-10`; no other reports)
