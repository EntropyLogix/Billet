# Decision: B98, round 01

## Verdict

changes needed

## Changes

### D1 (P1) The test of two sessions that end together waits for both role lines

- Change: lead-1. In `loop_sessions_that_end_together_both_stay_recorded`, the wait loop goes on until the file has both role lines (`supervisor` lines not counted), not until it has 2 lines.
- Where: `tests/cli.rs:12542`.
- Done when: the test binary run 16 times at the same time (`--exact loop_sessions_that_end_together_both_stay_recorded`) passes 16 times; `cargo test --locked` passes.

### D2 (P2) Rows in order of first start

- Change: 2-1. Rows (and sessions in a row) are in the order of the first `started` of each row, not the order of the lines in `sessions.jsonl`. `supervisor` row, then `Total`, stay last.
- Where: `loop/bin/loop` `report_data` (`sort_by(.n)`) and `report_table`.
- Done when: a test where a session that started later ends first (for example `dev` 10:00:00-10:01:00, then the line of `audit-2` 10:01:30-10:02:00, then the line of `lead` 10:01:10-10:05:00) gives rows `dev`, `lead`, `audit-2`.

### D3 (P2) A transcript that cannot be read gives `n/a`

- Change: 2-2. When a selected transcript file cannot be read, or none of its lines is JSON, the four token cells of that session are `n/a` (and `Total` follows the `+` / `n/a` rule). A file that is read and has JSON lines but no answers stays `0`. Exit code 0.
- Where: `loop/bin/loop` `report_tokens` (`cat "$@" 2>/dev/null | report_cells`) and `report_cells`.
- Done when: tests with a file without read permission and a file with the text `garbage` give `n/a` in the four cells, `+` in `Total` where other rows have values, and exit code 0.

### D4 (P2) Test for a wait that overlaps a part of another session

- Change: 2-3. A test where the wait of one session for an answer overlaps a part of another session, which asserts the header.
- Where: `tests/cli.rs` (`loop_report_splits_the_wall_time_in_three` or a new test).
- Done when: for `dev` parts 10:00:00-10:01:00 and 10:03:00-10:04:00 (one session) and `lead` 10:01:40-10:03:20, the header has `wall time 4m00s, active 3m20s, waiting 40s, other 0s`; with `($wt | cut($act))` changed to `($wt | span)` the test fails.

### D5 (P3) A bad line does not hide the other sessions

- Change: 2-4. A line of `sessions.jsonl` whose `started`, `part_started` or `ended` time cannot be read is left out; the other sessions are in the report; no `jq` error on standard error; exit code 0. `Run of ID: no sessions yet` only when no session with good lines ended.
- Where: `loop/bin/loop` `report_data` (`def e`) and `role_report`.
- Done when: a test with one good ended session and one line with `"started":"bad"` (and one with `"ended":""` for an ended role) shows the good session's row and exit code 0.

### D6 (P2) "started again" only after a failed, stopped or gone session

- Change: the person's decision (point 1 b in `questions/10-lead.md`). A session is "started again" only when it starts after a session of the same role and round whose last line has an `exit` other than `0` (a number other than 0, `stopped` or `gone`). A second session of a role and round after a session with exit `0` (for example the designer after a contract audit with `changes needed`) is not in the line. "failed" stays: last line with an exit that is a number other than 0.
- Where: `loop/bin/loop` `report_data` (the `F` records, `.[1:]` of each role and round); `loop/README.md` `### Report` if it says what "started again" is.
- Done when: a test with designer `00` (exit 0), contract-audit `00`, designer `00` again (exit 0) gives `sessions failed or started again: 0`; the existing cases (stopped then again; failed then again) still give `dev 01 started again`; the description of B98 has the new text (see below).

Contract points changed by the person's decision: the description, part "Change", the line under the table "sessions that failed or were started again", and Done when, the item for `sessions failed or started again`. This overrides design.md rule 3 under the table and architecture D12 (the description wins). Exact new text: in `questions/10-lead.md`. The person said yes; `blt update B98` made the change, with a note by lead.

## Rejected points

| Point | Reason |
| --- | --- |
| Codex model of an answer from the last `turn_context`, not `payload.model` (handoff "Disputed") | The person accepted it (point 2): a real rollout has no `model` in `token_usage_record`. No change. |
| `report ID` in `loop/SKILL.md` (handoff "Disputed") | The person accepted it (point 3): the test `loop_shows_people_only_the_usage_forms` needs it. No change. |
| `round NN: unrecognized verdict` (handoff "Disputed") | The person accepted it (point 4). No change. |
| Empty `Change:` line gives `commit: none` (handoff "Disputed") | Architecture D11 says so. No change. |
| Report 2 "Not verified": resumed Codex session with older `token_count` files | Not reproduced; needs a real resumed Codex session. No change. |

## Decided by the person

Answer in `questions/10-lead.md`: "1 b, 2 as advised, 3 as advised, 4 as advised." So: "started again" is changed in B98 (D6); points 2, 3 and 4 need no change. Second answer: "yes" to the exact new contract text; the description of B98 now has it.

## Sources

- Reports: `review/round-01/audit-2.md` (findings 2-1 to 2-4, all accepted), `review/round-01/audit-lead.md` (lead-1).
- Contract notes: CA1 done (handoff "Contract notes"; checked in `audit-lead.md`).
- `loop/bin/loop` `session_stop` (`exit` `stopped`) and `session_report` (`exit` `gone`), read for D6.
