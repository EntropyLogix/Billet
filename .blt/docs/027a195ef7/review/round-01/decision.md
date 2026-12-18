# Decision: B189, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Old role rules follow the work contract (lead-1)

- Change: the rule "Never pass an answer the person did not agree to." and the rule "Commit code only when asked." say that a decision in chapter `cruise` counts as the person's agreement or request for what it covers. Without such a decision both rules stay as now.
- Where: `loop/roles/navigator.md:34` and `:176`; the role test in `tests/cli.rs`; the snapshots with the role text.
- Done when: `loop_navigator_role_text_and_docs` checks both changed rules and passes; no rule in the role text forbids what a `cruise` decision allows.

### D2 (P3) Make the topic before `decide` (lead-2)

- Change: the section `## Work contract` names `{{LOOP}} navigate topic cruise.TOPIC TEXT` before `{{LOOP}} navigate decide cruise.TOPIC TEXT`.
- Where: `loop/roles/navigator.md:130-132`; the role test in `tests/cli.rs`; the snapshots with the role text.
- Done when: in a new project the commands of the section, run in the order given, all have exit code 0; the role test checks the topic command.

### D3 (P3) README question 2 as in the contract (lead-3)

- Change: put backticks around `blt-loop audit ID --gate` in question 2.
- Where: `loop/README.md:715` and the same text in `tests/cli.rs:48270`.
- Done when: 8 of 8 question lines of `blt show B189` are whole lines in `loop/README.md`; the role and doc test passes.

## Rejected points

| Point | Reason |
| --- | --- |
| Hint to go on with an interview stopped in the middle | The contract asks for the hint only with no chapter `cruise`; the role text says to ask at a stop no decision covers. |

## Decided by the person

Answers given by the navigator in the lead's session; the message says Adam gave the navigator these decisions.

1. A `cruise` decision counts as the person's agreement, also for commits (D1): yes.
2. An interview stopped in the middle gives `Work contract: chapter cruise` and no hint: keep the contract as it is. No change.
3. The test `loop_engine_repeated_stop_block_appended_and_printed_once` failed once in the gates: not part of this issue; the navigator added B199 for it.

No contract point is changed.

## Sources

- `audit-lead.md`: lead-1, lead-2, lead-3. All three checked again before this decision: role text read, commands run in a temporary project, question lines compared.
- `audit-2.md`: accepted, no findings. It saw the missing backticks of lead-3 and did not count them.
