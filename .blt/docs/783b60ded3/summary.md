# Archive: B287

## Work

Checked the agent texts changed since B282 against the Basic English rule (loop file, channel, talk). Fixed wording defects, shortened the channel paragraph in `loop/roles/navigator.md` with every rule kept, named the local file in `loop/README.md`, and added the rule: use `--person` only for words the person asked you to send. Tests and snapshots updated.

## Decisions

- Round 02 added the `--person` rule (item 6 of B268), because no role text had it and an agent could sign its own words as the person's.

## Rejected points

- Short `cruise --wait` in the role text: same form is in the README, and the program prints the full command.
- Dropped `When Channel: is set`: the section prints only when a channel is set; no rule lost.
- Code spans split over two lines: taste, not the rule.

## Commits

ba78277 Check agent texts changed since B282

## Full documents

Full documents commit: b1f64208f915c4c003c951044454fb3959af68d4
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/783b60ded3/review/round-01/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/783b60ded3/review/round-01/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/783b60ded3/review/round-01/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/783b60ded3/review/round-02/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/783b60ded3/review/round-02/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/783b60ded3/review/round-02/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/783b60ded3/sessions.jsonl'
