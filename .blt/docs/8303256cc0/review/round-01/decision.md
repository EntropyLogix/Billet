# Decision: B156, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Check handoff contents after close refuses (`lead-1`)

- Change: Keep the Git status check. Read `handoff.md` before `close` and compare its bytes after the refusal.
- Where: `tests/cli.rs:15764-15784`
- Done when: The close test passes on the real code and fails if the HEAD-none guard appends a byte to the handoff.

### D2 (P2) Test that report does not send `none` to Git (`lead-2`)

- Change: Add a report test with a completed session and an accepted `HEAD none` handoff. Make the first commit without changing the handoff. Run `report` with `GIT_TRACE2_EVENT` and check for exit 0, `commit: none`, empty stderr, and no Git start with a `none` argument.
- Where: `tests/cli.rs`, report tests for `src/loop/report/proof.rs:363`
- Done when: The report test passes on the real code and fails if the guard checks for `none` only while the current HEAD has no commit.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings are accepted. |

## Decided by the person

No new decision was needed. The contract and scope did not change.

## Sources

- `handoff.md`, round 01
- `audit-lead.md`, round 01 (the only audit report)
