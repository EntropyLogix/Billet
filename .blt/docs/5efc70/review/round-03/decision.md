# Decision: B98, round 03

## Verdict

changes needed

## Changes

### D1 (P3) The D3 test checks the row form the table prints

- Change: 2-1. The assertion that there is no `dev 02` row matches the real row form: no line of the table starts with `dev` followed by spaces and round `02`.
- Where: `tests/cli.rs:21824` (`loop_report_counts_a_round_whose_only_session_still_runs`).
- Done when: the test passes; run once in a copy, the same assertion fails on the test output with an added line `dev    02            1  claude ...` (the form of the `dev 01` row).

### D2 (P3) The code takes only a line whose first character is `{`

- Change: 2-2. The JSON check in `report_tokens` takes the first line whose first character is `{`, as the person's rule (choice 1 a, round 02) and README `### Report` say. A line with spaces before `{` is not that line.
- Where: `loop/bin/loop:4164` (`'^[[:space:]]*{'`); `tests/cli.rs:21800` (case `"preamble\n  {\"type\":\"user\"}\n"`).
- Done when: the case at `tests/cli.rs:21800` has no spaces before `{` and still gives `1 2 3 4`; a new case `"  {\"type\":\"user\"}\n"` (only an indented line) gives `n/a` x4; README `loop/README.md:344-348` is not changed.

### D3 (P3) A test proves that only the first line that starts with `{` decides

- Change: lead-1. A test with a subagent file whose first line that starts with `{` is not JSON and whose next line is a JSON object.
- Where: `tests/cli.rs` (`loop_report_shows_n_a_when_a_subagent_file_is_not_json` or a new test).
- Done when: `report_with_subagent_file(..., "{broken\n{\"type\":\"user\"}\n", 0o644)` gives `n/a` x4; in a copy with its own `target/`, with `-m 1` removed from `loop/bin/loop:4164`, the test fails.

## Rejected points

| Point | Reason |
| --- | --- |
| 2-2, other way: README allows spaces before `{` | The person chose the rule "first line that starts with `{`" (round 02, choice 1 a); the code follows the rule, the rule does not change. |
| Report 2 and lead "Not verified": real `work` run and real Codex rollout | Not reproduced; needs a real run made with this branch. No change. |

## Decided by the person

No contract or scope point in this round: D1-D3 are tests and code that follow decisions already made (round 02, `questions/13-lead.md`, choice 1 a). No question asked. No contract point changed; the description of B98 stays as it is.

## Sources

- Reports: `review/round-03/audit-2.md` (2-1, 2-2, both accepted), `review/round-03/audit-lead.md` (lead-1, accepted). Both finished; none in progress.
- Previous decision: D1-D3 of `round-02/decision.md` done (checked in `audit-lead.md`), with 2-1, 2-2 and lead-1 as the rest.
- Contract notes: CA1 done in round 01 with no change (handoff "Contract notes"; checked in `audit-lead.md`).
