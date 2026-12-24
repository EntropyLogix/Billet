# Archive: B283

## Work

Removed `supervisor.projects`. Added an optional local loop file `.blt/loop.json` (key `supervisor` only). Profiles, named agents and the default are found first there, then in the person's file. The file is read from the main checkout only. Each profile and agent keeps its source file, and `(local)` marks it in `config --show`, `work` and cruise. `receive` accepts the file with no `.gitignore` rule. Docs, tests and `.gitignore` updated.

## Decisions

Person: no transition for `supervisor.projects`; a local entry replaces the whole entry of the same name; Git rules for the file are not set by Billet. Navigator: keep the code small and save the source file of each entry once.

## Rejected points

None recorded.

## Commits

c5d0a4e Read profiles and agents first from a local loop file of the project

## Full documents

Full documents commit: b1f64208f915c4c003c951044454fb3959af68d4
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8112160f5c/review/round-01/audit-gate.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8112160f5c/review/round-01/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8112160f5c/review/round-01/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8112160f5c/review/round-02/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8112160f5c/review/round-02/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8112160f5c/review/round-02/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/8112160f5c/sessions.jsonl'
