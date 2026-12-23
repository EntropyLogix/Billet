# Decision: B268, round 05

## Verdict

changes needed

## Changes

### D1 (lead-1, P1) Take the race out of `loop_navigator_channel_empty_first_say_list_and_wait`

- Change: the code is right (first use with 20 or fewer messages shows them, so the waiter shows `hello` and ends). Change only the test: it must not need the waiter to still run after `hello`. For example, accept that the wait output has `hello`, or start the waiter before any message. Keep the check of round-03 D5: a writer that starts in a channel with 20 or fewer messages gets all 25 later replies and no `older messages not shown` line.
- Where: `tests/cli.rs:85290-85350`, assertion `:85315`.
- Done when: the test passes 20 of 20 alone, and two full suite runs after the last edit pass; the handoff gives these results.

### D2 (lead-2, P3) Test the third cruise wait path of round-04 D1

- Change: add a test step for `navigate cruise --wait` after the run ended (`read_ended_run`) with a bad own `WRITER.json`: the output has a `Next:` line that names the file, and the file is unchanged. No product code change.
- Where: `tests/cli.rs` (`loop_navigator_cruise_waits_keep_next_line_on_bad_own_channel_files` or a new test); path `src/loop/cruise.rs:1304`.
- Done when: the test fails when `cruise.rs:1304` uses `map_err(|e| io::Error::other(e.message()))` in place of `listen_refusal`, and passes with the code as it is.

## Rejected points

| Point | Reason |
| --- | --- |
| The `navigate channel` list shows a bad own state as a `Warning:` line with exit 0 | The list only reads and marks nothing; round-03 D4 asks a refusal only from commands that mark. One line names the file. Not changed. |

## Decided by the person

None in this round. No contract point is changed.

## Sources

- `.blt/docs/274d3dd1df/review/round-05/audit-lead.md` (lead-1, lead-2; no other reports in this round)
- `.blt/docs/274d3dd1df/review/round-05/handoff.md`
- `.blt/docs/274d3dd1df/review/round-04/decision.md`
- `cd /config/workspace/Billet && blt show B268` (Hash `fcecd0bbeac1edc4`)
