# Decision: B57, round 02

## Verdict

accepted

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |
| A session with an open question that ended with a non-zero exit code (audit-lead.md, "Not verified") | Outside the contract cases, as decided in round 01; the supervisor answers questions before it looks at exit codes (`roles/supervisor.md`, "Results of wait"). |

## Decided by the person

None. No contract or scope point is open, and no contract point is changed. D1 of round 01 is done: `loop_session_does_not_start_a_gone_role_again` (`tests/cli.rs:11551`) passes and catches the mutant named in that decision.

## Sources

- .blt/docs/83d66f/review/round-02/audit-lead.md (the only report of this round; `blt-loop status B57` lists no other auditor)
