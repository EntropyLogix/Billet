# Decision: B68, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test the contract auditor on an issue claimed by the designer or the architect

- Change: a test starts `session start ID audit` on an issue claimed by `designer` and on one claimed by `architect`, and asserts `Started: 00-contract-audit`. (2-1)
- Where: `tests/cli.rs` (`loop_session_starts_the_contract_auditor` or a new test); code `loop/bin/loop:2735`.
- Done when: the test passes; with `claimed:designer | claimed:architect | ` removed from `loop/bin/loop:2735`, it fails.

### D2 (P2) Test that the contract auditor uses `audit.lead`

- Change: the test uses a profile where `audit.lead` differs from every other role in agent, model or effort, and asserts the `audit.lead` values in `Started:`, the `sessions.jsonl` line and the `status` mark of `contract-audit.md`. (2-2)
- Where: `tests/cli.rs:11201`, `11225`, `11231`; code `loop/bin/loop:2763`.
- Done when: the test passes; with `setting=$(role_setting architect)` (or any role other than `lead`) at `loop/bin/loop:2763`, it fails.

### D3 (P2) Repeat rule for designer, architect and contract audit sessions (option A of the person)

- Change: in one round, `session start` starts these sessions again only in these cases:
  - the contract audit, when a designer or architect session ended after the last contract audit session, or when the issue is open and `contract-audit.md` says `changes needed` (the person changed the contract by hand);
  - the designer or the architect, when a contract audit session with `changes needed` ended after its own last session.
  Every other repeat is refused with "a session of KEY in round RR of ID already exists; blt-loop does not start it again." A running session is refused as now. Update the `session start` text in `loop/README.md` (it now says "only after a session of another role") to this rule, in Basic English. (2-5, lead-1)
- Where: `loop/bin/loop:2780`–`2794`; `loop/README.md:159`–`161`; tests in `tests/cli.rs` (the case at `11243`–`11247` changes).
- Done when: tests show each allowed case starts (contract audit after designer; after architect; on an open issue with `changes needed` after `blt unclaim`; designer and architect after a contract audit with `changes needed`) and each refused case prints "already exists" (designer, architect, designer with no contract audit between; contract audit after contract audit while claimed by the contract auditor; designer or architect after a contract audit with `no findings`; contract audit after `no findings` on an open issue). A mutant that drops either allowed condition, or the `changes needed` check, fails a test.

### D4 (P3) One label, one meaning in `status` and `dev`

- Change: the line with the decision of the preparation note is `Contract audit decision: <needed|not needed|not decided>` in `status`, and `Contract audit decision: <...> (supervisor NOTE)` in `dev`. `Contract audit:` stays only for the `contract-audit.md` line. Update the tests and README text that name the old label. (2-3)
- Where: `loop/bin/loop:802`, `loop/bin/loop:2250`; `tests/cli.rs:11297`, `11302`.
- Done when: `loop_shows_the_contract_audit_decision` asserts the new labels and passes; on an open issue with a preparation note and `contract-audit.md`, `status` has exactly one line that starts with `Contract audit:`.

### D5 (P3) Test that only the decision part of the note is read

- Change: a test case whose decision part has no contract audit decision and whose reason has "contract audit needed" (for example `preparation: designer not needed, architect needed: contract audit needed later`) shows `not decided` in `status` and `dev`. (2-4)
- Where: `tests/cli.rs:11285`; code `loop/bin/loop:848`.
- Done when: the test passes; with `choices=$1` at `loop/bin/loop:848`, it fails.

### D6 (P3) Read the decision from the first "preparation: "

- Change: `prepared_audit` reads the decision from the text between the first "preparation: " and the next ":". (lead-2)
- Where: `loop/bin/loop:848`; test in `tests/cli.rs` (`loop_shows_the_contract_audit_decision`).
- Done when: a test with the note `preparation: designer needed, architect needed, contract audit needed: the old preparation: said contract audit not needed` shows `needed` in `status` and `dev`, and passes.

### D7 (P3) Tests for the two round checks

- Change: (a) a test where a session of another round is the last session, and the repeat rule of D3 still refuses a second session of the same role in round 00; (b) a test where two rounds of the same role have different agent, model or effort in `sessions.jsonl`, and `status` shows each round's own values. (2-6)
- Where: round check in the repeat rule (`loop/bin/loop:2781` now); `made_by` (`loop/bin/loop:3149`).
- Done when: both tests pass; with the round check removed from the repeat rule, (a) fails; with `select(.role == $role)` in `made_by`, (b) fails. For all changes: `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` exit 0.

## Rejected points

| Point | Reason |
| --- | --- |
| Option B and C of the repeat rule | The person chose A. |
| Not verified: more than 99 sessions in one run | Not reproduced; no change in this issue. |

## Decided by the person

- Repeat rule of designer, architect and contract audit sessions (2-5, lead-1): option A (`.blt/docs/8a2c7d/questions/03-lead.md`). This is a new point of the contract part `### blt-loop (loop/bin/loop)`, which named no repeat rule. The person answered "A" but did not say "yes" to the replacement text, so the issue description is not changed; D3 above is the rule for this round.

## Sources

- `.blt/docs/8a2c7d/review/round-01/audit-2.md`
- `.blt/docs/8a2c7d/review/round-01/audit-lead.md`
- `.blt/docs/8a2c7d/questions/03-lead.md`
