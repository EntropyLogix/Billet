# Archive: B87

## Work

`--rounds N` limits contract audits and review rounds, each with its own count. Without it, the limit is `"rounds"` of the profile, else 3; `config` sets it and `config --show` shows it. At the limit `blt-loop` refuses `session start ID audit` before the developer; the note `contract audit: one more audit` lets one more start. The `work` header shows both counts. Docs, roles, help and site say this. Tests cover `2.0` and `1e1` in a profile, `--profile NAME`, `session one` runs and old run files. Accepted in round 05.

## Decisions

- Contract point 4 adds `site/index.html` (contract audit limit 3 by default): the site came to `main` after B87 was made.

## Rejected points

- Count contract audits per run: the contract says "its own count"; per issue keeps the old behavior.

## Commits

a3e7969 Let rounds limit contract audits too

## Full documents

Full documents commit: 1371a3fd8050de8f2e63900d6570d3ab91d09083
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/questions/09-lead.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-01/audit-2.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-01/audit-lead.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-01/decision.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-01/handoff.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-02/audit-2.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-02/audit-lead.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-02/decision.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-02/handoff.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-03/audit-2.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-03/audit-lead.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-03/decision.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-03/handoff.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-04/audit-2.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-04/audit-lead.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-04/decision.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-04/handoff.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-05/audit-2.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-05/audit-lead.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-05/decision.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/review/round-05/handoff.md'
git show '1371a3fd8050de8f2e63900d6570d3ab91d09083:.blt/docs/9e44f8/sessions.jsonl'
