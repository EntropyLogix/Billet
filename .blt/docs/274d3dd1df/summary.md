# Archive: B268

## Work

The navigator channel has own files in `DIR/channel/`: one `WRITER.jsonl` and `WRITER.json` per writer, with a machine ID. Settings `shared`, `channel`, `talk`, `listen` are separate for each project. Read marks, listener status, names, and `say` to all navigators were added.

## Decisions

- A terminal message is also unread for the navigator of that project; no `--allow` needed.
- Names: `Billet`, then `Billet (Mac)`, then `Billet (Mac, a1b)`.
- Show the missing-channel line only when another project has a channel or this one has shared notes.
- Machine ID is kept once in STATE, not in `~/.config`. No Git checks for channel files.

## Rejected points

- Start refuses on a bad own `WRITER.json`, list shows a warning only: by the round 03 rule.

## Commits

a7e5871 Give the navigator channel own files, separate settings and listener status
(closing commit 21d5987)

## Full documents

git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/architecture.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/contract-audit.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/questions/01-architect.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/questions/03-gate.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-01/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-02/audit-gate.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-02/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-02/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-03/audit-2.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-03/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-03/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-03/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-04/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-04/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-04/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-05/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-05/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-05/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-06/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-06/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/review/round-06/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/274d3dd1df/sessions.jsonl'
