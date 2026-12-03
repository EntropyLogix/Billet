# Decision: B65, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Test the round in the failure read of `session one` (lead-1)

- Change: add a test where `audit-2` failed in one round, and in the next
  round `audit-2.md` exists with no failed `audit-2` session of that
  round.
- Where: `tests/cli.rs` (a `loop_session_one_*` test); product code
  `loop/bin/loop` `recorded_failure` only if the test shows a fault.
- Done when: in that next round, `session one ID audit --extra 2` is
  refused with `REPORT already exists; blt-loop does not start a second
  auditor 2.`, and `session one ID audit --extra` does not take 2. The
  mutant that drops `and .round == $round` from `recorded_failure` makes
  the test fail.

### D2 (P3) Test that a failed start ends the one-role run (lead-2)

- Change: add a test where `session one` fails after it made the run (for
  example `questions` in the issue's documents is a file, so `mkdir`
  fails).
- Where: `tests/cli.rs` (a `loop_session_one_*` test).
- Done when: that `session one` exits 2; the run file has `state=ended`;
  after the cause is removed, the next `session one` of the same role
  starts. The mutant that replaces `(session_launch) || { set_value
  "$RUN_FILE" state ended; exit 2; }` with `session_launch` makes the test
  fail.

### D3 (P3) Short, clear Basic English in text for agents (lead-3)

- Change, each with one meaning and as few words as possible:
  - `loop/roles/invoke-off.md:10-11`: name the person before any pronoun
    (no "they" before "the person").
  - `loop/roles/invoke.md:4-6`: a full sentence for where the role runs
    when the person's words do not say where.
  - `loop/roles/invoke.md:32-33`: "waits" for "blocks"; a full condition
    for the `running` case (if wait prints `running`, run it again).
  - `loop/roles/config.md` step 4: a profile is made only when the person
    wants one; a file with only `"invoke"` is valid.
- Where: the files above.
- Done when: the texts read as above; the rule guards of
  `loop_shows_people_only_the_usage_forms` and the `invoke` tests pass
  unchanged.

### D4 (P3) Remove the reason line from `roles/invoke.md`

- Change: remove the last paragraph of `loop/roles/invoke.md` ("A new
  session is better for an audit: it sees only the contract and the code,
  and runs with the model of the profile."). The agent does not choose the
  place (the value or the person's words do), so the line costs tokens and
  gives no action. The reason stays in `loop/README.md` ("Roles from
  words"), as the Docs part of the contract asks.
- Where: `loop/roles/invoke.md`.
- Done when: the paragraph is not in the file; `loop/README.md` keeps its
  paragraph; tests pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Handoff "Disputed": `{{LOOP}} work ID` in `roles/invoke.md` | Accepted as is: the rendered output of `blt-loop invoke` has the exact sentence, and a test checks it. |
| Handoff "Disputed": `dev` preparation before the `audit-N.md` template in `session start` | Accepted as is: the two never happen in one call. |

## Decided by the person

In the lead session of 2026-12-03 the person chose D1, D2 and D3 (all
three findings), and to remove the reason line from `roles/invoke.md`
(D4). D4 changes the Approach of the architecture (`roles/invoke.md`,
"What a new session is good for (one line)"); no point of the contract
(`blt show B65`) changes: the contract asks for this reason only in
`loop/README.md`. The person also asked that all text for agents be short,
clear Basic English with one meaning (AGENTS.md).

## Sources

- `.blt/docs/4afeb5/review/round-01/audit-lead.md` (the only report of the
  round; no extra auditor reports).
- `blt show B65`, `.blt/docs/4afeb5/architecture.md`,
  `.blt/docs/4afeb5/review/round-01/handoff.md`.
