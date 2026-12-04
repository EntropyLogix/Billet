# Archive: B71

## Work

The `work` header shows the preparation done by hand: `Designer:` and `Architect:` with `reviewed (NOTE)` or `not reviewed`, and `Contract audit:` with the verdict and if a later designer or architect note exists. The supervisor does not run a role that is done, unless the last contract audit says `changes needed`, is later than its note, and `Next:` names it. After `changes needed`, `Next:` names only the roles that wrote the contract: findings get `Owner: designer | architect` when both wrote it; with no notes, `Next:` says to change the contract by hand. The `dev` and `status` headers show `done by hand`. README and tests were updated.

## Decisions

- The supervisor runs again only the roles that `Next:` names, and asks the person when `Next:` says to change the contract by hand; the contract text was changed to match.
- The supervisor's preparation step also works on an issue still claimed by a contract role.

## Rejected points

- `Contract audit:` during a running audit shows the time of an older note: the line is still true, and the contract does not name this case.

## Commits

8e05848 Let the supervisor see preparation done by hand

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/706fbe/questions/03-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/706fbe/review/round-01/audit-2.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/706fbe/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/706fbe/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/706fbe/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/706fbe/review/round-02/audit-2.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/706fbe/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/706fbe/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/706fbe/review/round-02/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/706fbe/sessions.jsonl'
