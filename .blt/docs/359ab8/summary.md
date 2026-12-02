# Archive: B38

## Work

- Updated `crew/roles/dev.md`, `crew/roles/common.md`, and `crew/README.md` (with `crew/roles/lead.md` already on `main`) so the developer and lead may run `blt update ID --body -` only after showing the exact new text and getting the person's yes in the same session, changing only those points and leaving a role note.
- Updated `crew/bin/crew` and `src/commands.rs` so a person-requested `architect first:` or `designer first:` revise records the note count for same-second ordering and routes `blt-crew status` and blocked `blt-crew dev` to that role until its ready note.
- Added CLI tests in `tests/cli.rs` for the prompt gates, command order, README rules, and first-role routing.

## Decisions

- Keep agent prompts as short as possible while staying clear and exact, so role prompts do not repeat README details.
- Move the uncommitted B38 changes from `main` to branch `b38-let-crew-roles-act-on-contract-decisions` in `../Billet-b38`, drop the old uncommitted changes there, and leave commit `5e62594` unchanged so B38 follows the worktree rule without rewriting `main`.

## Rejected points

None.

## Commits

b7e6f8d Let crew roles act on the person's contract decisions
33a8d79 Close the contract decisions issue

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-04/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-05/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-05/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-05/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-06/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-06/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-06/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-07/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-07/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-07/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-08/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-08/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-08/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-09/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-09/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-09/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-10/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-10/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/359ab8/review/round-10/handoff.md'
