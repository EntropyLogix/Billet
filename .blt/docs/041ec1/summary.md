# Archive: B26

## Work

- `blt-crew status ID` now shows verdict keywords and finding or change counts by priority without times, skipping template placeholder headings read from `crew/templates/`.
- `blt-crew status ID ROUND` shows one round's handoff path, full `## Verdict` sections, and finding or change headings (or only `in progress`), and refuses missing or invalid rounds with the round count.
- `Next:`, crew roles, `crew/SKILL.md`, and the READMEs use the same verdict keywords and document `status ID [ROUND]`.

## Decisions

- Do not count or list template placeholder headings (`<auditor>-1 (P?) Title`, `D1 (P?) Title`), reading them from `crew/templates/` instead of hard-coding them, so real `(P?)` headings still count.
- Show `###` headings in `blt-crew status ID ROUND` only for finished reports and decisions, matching overview counts and the rule that an in-progress document is not a result.

## Rejected points

- Unrecognized decision verdict gives `Next:` "the lead continues the round", because the lead must fix the verdict before rework or close.
- Round view omits `Issue:` and `Next:`, because it shows that round only.
- `###` lines inside fenced code blocks and CRLF placeholder headings were left unchanged as outside the contract and unseen in real data.
- Priority breakdown tracks P1–P3 only, because crew uses only P1–P3 priorities.

## Commits

5051f91 Show review results by round in blt-crew status

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/041ec1/review/round-04/handoff.md'
