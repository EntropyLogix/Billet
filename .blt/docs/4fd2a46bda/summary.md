# Archive: B195

## Work

Added round-kind and full-round fuse rules for audits, and updated role texts, README, tests, and prompt snapshots:

- `src/loop/review_role.rs`: named three round kinds (`first round`, `later round`, `full round`). A full round runs when the two last decisions both have a P1 or P2 item. The first round after a reopen is a first round.
- `loop/roles/auditing.md`, `loop/roles/lead.md`, `loop/roles/dev.md`, `loop/README.md`: used the term "case group" for cases with the same cause on one path, keeping `Kind:` only for `normal use`, `forced failure`, and `rare system` (information only). Added rules to write one finding per case group, join findings of one case group, fix the cause and all cases in the group, and list tests for each case.
- `tests/cli.rs` and `tests/snapshots/loop/{audit,dev}/*/expected.json`: updated role text checks, word limits (dev 480, lead 400), and snapshots. Added round 07 in `loop_audit_names_the_round_kind` (P2 then P3-only gives `later round`).

## Decisions

None. No contract point was changed by the person.

## Rejected points

- Reset the fuse at a reopen (round 01, report 2): no change; the contract says "the decisions of the two last rounds" and only asks that the first round after a reopen is a first round.
- Round 01 `audit-2.md` verdict `accepted`: not followed because lead-1 and lead-2 were reproduced.
- Two lock tests failed once in a full run (round 02, report 2): unrelated to round-kind code and passed on reruns.

## Commits

f256e22 Audit later rounds by kind with a full round after a tail

## Full documents

Full documents commit: 7177fc592234469f08b7c8ca5e3470127e581a80
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fd2a46bda/review/round-01/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fd2a46bda/review/round-01/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fd2a46bda/review/round-01/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fd2a46bda/review/round-01/handoff.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fd2a46bda/review/round-02/audit-2.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fd2a46bda/review/round-02/audit-lead.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fd2a46bda/review/round-02/decision.md'
git show '7177fc592234469f08b7c8ca5e3470127e581a80:.blt/docs/4fd2a46bda/review/round-02/handoff.md'
