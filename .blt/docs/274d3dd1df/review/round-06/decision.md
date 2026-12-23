# Decision: B268, round 06

## Verdict

accepted

## Changes

### D1 (round-05 lead-1) Test the first-use waiter without a race

- Change: the test stores output when the waiter ends after the first `hello` message, then joins that output with the later `inbox` read. It still checks all 25 replies and no `older messages not shown` line.
- Place: `tests/cli.rs`, `loop_navigator_channel_empty_first_say_list_and_wait`.
- Proof: the exact test passed. The full suite passed twice after the audit run.

### D2 (round-05 lead-2) Cover cruise wait after an ended run

- Change: the test stops the cruise run, corrupts the own `WRITER.json`, runs `cruise --wait`, and checks the `Next:` line names the file and the bytes remain unchanged.
- Place: `tests/cli.rs`, `loop_navigator_cruise_waits_keep_next_line_on_bad_own_channel_files`.
- Proof: the exact test passed. A temporary-copy mutant using the old plain error mapping at `src/loop/cruise.rs:1304` failed the test because it emitted no `Next:` line.

## Rejected points

None.

## Contract points changed by the person's decision

None. CA1, CA2, CA3 and CA4 remain unchanged.

## Sources

- `.blt/docs/274d3dd1df/review/round-06/audit-lead.md`
- `.blt/docs/274d3dd1df/review/round-05/decision.md`
- `.blt/docs/274d3dd1df/review/round-06/handoff.md`
