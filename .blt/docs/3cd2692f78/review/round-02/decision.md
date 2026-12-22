# Decision: B249, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Reject unreadable reset fields without a crash

- Change: Check the field boundaries and digits before reading an ISO date or numeric zone offset. An unreadable field must not hide a known limit or stop the engine.
- Where: `src/loop/usage.rs`, ISO date and zone parsing.
- Done when: Both inputs in `lead-1` give a limit without a reset and the next entry can start. Valid ISO dates and offsets still work.

### D2 (P1) Read the reported OpenCode date

- Change: List and read `They reset at 2026/10/28 9:00.` from the cited report. Use a separate source for any other date form claimed as real.
- Where: B249 documents; `src/loop/usage.rs`; OpenCode catalog tests in `tests/cli.rs`.
- Done when: The actual text in its JSON error starts the next entry and stores `1793174400` at `2026-10-26T08:00:00Z` in `Europe/Warsaw`. A past explicit date does not become a new wait. Source: `lead-2`.

### D3 (P1) Use the final AGY result

- Change: Do not look past an AGY final result with an ordinary error for an earlier quota line.
- Where: `src/loop/usage.rs`; AGY engine cases in `tests/cli.rs`.
- Done when: The stream in `lead-3` ends as `failed` with no fallback. The B247 logs and result-only quota still give the right reset and start the next entry. A successful result still blocks an earlier quota line.

### D4 (P1) Keep spend check and denial errors as failures

- Change: Do not treat a mention or denial of a spend-limit or spend-cap event as proof that the cap was hit.
- Where: `src/loop/usage.rs`; failure and fallback cases in `tests/cli.rs`.
- Done when: The plain and JSON cases in `lead-4` follow the ordinary failure path. Direct API-key, project, and workspace spend-limit and spend-cap errors still start the next entry.

### D5 (P1) Keep the Pi retry delay

- Change: List and read the Google quota error and `retryDelay` carried in the Pi assistant error. Keep no-wait Pi limits and ordinary Pi errors distinct.
- Where: B249 documents; `src/loop/usage.rs`; Pi catalog tests in `tests/cli.rs`.
- Done when: The nested provider error in `lead-5` starts the next entry and stores `1797775536` at `1797775500`. Existing Pi cases still pass.

### D6 (P1) Read zones on supported hosts

- Change: Use working named and local zone data on supported systems. Do not require a Unix zone file layout for Windows.
- Where: `src/loop/usage.rs`; zone and engine tests.
- Done when: The three cases in `lead-6` keep the right marks on a standard Windows setup without Unix zone files, as on Linux. Test the zone data path where it differs by system. An unknown zone must not cause a wrong reset.

### D7 (P1) Keep the correct day for clock-only resets

- Change: Check both real matches in the repeated hour. Use the meaning of Codex's same-day form when a saved log is read after its reset.
- Where: `src/loop/usage.rs`; clock and resume cases.
- Done when: The fall clock case stores `1793515800`; the Codex replay in `lead-7` does not start a new wait until `1797840600`. Ordinary future same-day clocks still keep their mark.

### D8 (P2) Tie catalog tests to real provider messages

- Change: Fix the source and fixture gaps in `lead-8`. Include Codex's real named-limit and workspace member templates and any retry text they give. Mark strings known only from Billet fixtures as such, not as provider quotes.
- Where: B249 documents; the catalog engine tests in `tests/cli.rs`.
- Done when: Each real row has a traceable source, log shape, and reset form if present. The tests use those forms and check fallback and the saved reset, if any. The README gates pass.

## Rejected points

None.

## Decided by the person

No contract or scope change in this round. All changes apply the current contract.

## Sources

- `blt show B249`
- `handoff.md`
- `audit-lead.md` (no other auditor reports)
