# Decision: B249, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Read the final AGY quota result

- Change: Read `event: result` with `result.status: ERROR` and its nested error as an AGY error. Do not treat a successful result or other agent text as a limit.
- Where: `src/loop/usage.rs`; AGY case in `tests/cli.rs`.
- Done when: A replay of the B247 log with exit `3` yields mark `1797784092` at `1797775500` and starts Codex without retrying AGY. A quota case with just the final result also works, and an AGY result with an ordinary error still fails. Source: `lead-1`.

### D2 (P1) Use the reset times the agents report

- Change: Read the clock and date forms in the list, not just durations or Devin's UTC clock. Use the zone in the message when it has one. Keep the compact duration and Devin reset behavior.
- Where: `src/loop/usage.rs`; reset checks in `tests/cli.rs`.
- Done when: Fixed-clock tests store the right timestamp for the Claude, Codex, and OpenCode cases in `lead-2`. Cases with no reset still have no timestamp.

### D3 (P1) Keep ordinary spend-limit errors as failures

- Change: Use messages that say a spend limit or cap was hit. Do not mark a limit just because an error names a spend limit or cap.
- Where: `src/loop/usage.rs`; failure and fallback cases in `tests/cli.rs`.
- Done when: The permission error in `lead-3` reaches `failed` and does not start the next entry. Real spend-limit and cap messages still start it.

### D4 (P2) Write a source list for all six agents

- Change: Give each real message or template its own source, log shape, and reset form if any. Include the full AGY and OpenCode forms above. Mark forms for which no local log was found.
- Where: B249 documents.
- Done when: Each entry can be traced to a source and to its test. Source: `lead-4`.

### D5 (P2) Test the engine for each form in the list

- Change: Run every form through the file scanner and the engine in tests. Check the next entry and the stored reset when present.
- Where: `tests/cli.rs`, or a test that drives the same engine path.
- Done when: All forms have these checks, a fault in the file scanner for OpenCode Go is caught, and the README gates pass. Source: `lead-5`.

## Rejected points

None.

## Decided by the person

No contract or scope change in this round.

## Sources

- `blt show B249`
- `handoff.md`
- `audit-lead.md` (no other audit reports)
