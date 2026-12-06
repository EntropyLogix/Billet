# Decision: B98, round 02

## Verdict

changes needed

## Changes

### D1 (P3) Test for an unreadable subagent file

- Change: 2-1. A test where a session has a readable main file with answers and a subagent file that cannot be read (mode 000); it asserts `n/a` in the four token cells of that row.
- Where: `tests/cli.rs` (`loop_report_shows_n_a_for_a_transcript_that_cannot_be_read` or a new test).
- Done when: the test passes; with `if [ ! -r "$file" ]; then` in `report_tokens` changed to `if false; then`, the test fails (run in a copy with its own `target/`: `env!("CARGO_MANIFEST_DIR")` in `tests/cli.rs` points to the place where the tests were built).

### D2 (P3) One JSON rule for each transcript file, and README says it

- Change: 2-3 and lead-1, the person's choice 1 a. A file is JSON when its first line that starts with `{` is a JSON object. The check is made for each selected file of the session, as the read check is: if one file cannot be read or is not JSON by this rule, the four token cells of the session are `n/a`. A file that is JSON but has no answers stays `0`. README `### Report` says this rule in place of "has no JSON line".
- Where: `loop/bin/loop:4163` (`report_tokens`, the `grep -h -m 1 ... -- "$@"` check over all files at once); `loop/README.md:344-346`.
- Done when: a test with a good main file (one answer) and a subagent file with the text `garbage` asserts `n/a` in the four cells; the existing cases of `loop_report_shows_n_a_for_a_transcript_that_cannot_be_read` still pass; README `### Report` has the rule (first line that starts with `{`, for each file, one bad file gives `n/a` for the session).

### D3 (P3) A round whose only session still runs is counted

- Change: 2-2, the person's choice 3. R in the header and the `round NN` lines under the table come from all good role lines of `sessions.jsonl`, also the lines of sessions that still run (design.md "Header": "R is the highest review round in `sessions.jsonl`"). The table, the sums and the four times still leave running sessions out.
- Where: `loop/bin/loop:4059` (`$R` from `$roles`) and `role_report` (`report_verdicts "${rounds:-0}"`).
- Done when: a test with lines `dev 01`, `lead 01` (ended), a line `dev 02` (first part ended) and a live state directory for `dev 02` gives a header with `2 review rounds` and `, 1 session still running`, a line `round 02: no decision`, and no `dev 02` row.

## Rejected points

| Point | Reason |
| --- | --- |
| Check every line of a file for JSON (handoff "Disputed", choice 1 b) | The person chose 1 a: the first line that starts with `{` decides (a rollout file can be 2 GB). |
| One unreadable file gives `n/a` for the whole session, not a part sum (handoff "Disputed") | The person accepted it (point 2); it is what D3 of round 01 says. No change. |
| Report 2 and lead "Not verified": real `work` run and real Codex rollout | Not reproduced; needs a real run made with this branch. No change. |

## Decided by the person

Answer in `questions/13-lead.md`: "all as advised". So: 1 a (D2), 2 accepted with no change, 3 change the code to the design (D3). No contract point changed; the description of B98 stays as it is.

## Sources

- Reports: `review/round-02/audit-2.md` (findings 2-1, 2-2, 2-3, all accepted), `review/round-02/audit-lead.md` (lead-1, accepted).
- Previous decision: D1-D6 of `round-01/decision.md` all done (checked in `audit-lead.md`: 16 parallel runs for D1, mutants for D2-D6).
- Contract notes: CA1 done with no code change (handoff "Contract notes"; checked in `audit-lead.md`).
