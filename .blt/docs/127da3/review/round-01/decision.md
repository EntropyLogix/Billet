# Decision: B92, round 01

## Verdict

accepted

## Changes

None. The developer has nothing to change.

## Rejected points

| Point | Reason |
| --- | --- |
| Community profile lists contributing, issue templates, pull request template, security policy (not verified) | Not a defect. It needs the files on `main` on GitHub; the person said not to commit or push (`questions/01-dev.md`). Verify after the person pushes: `gh api repos/EntropyLogix/Billet/community/profile` shows them `true`. |
| A direct push to `main` by the owner still works (not verified) | Not a defect. Ruleset 28806449 has bypass RepositoryRole 5 (admin), mode `always`, target `branch` (read again with `gh api` in this session). Verify with the person's push of this work to `main`. |
| "Packages" hidden from the home page (not done by the developer) | No API. The person said they do it (`questions/01-dev.md`). |

## Decided by the person

- `questions/01-dev.md`, answer 1: the developer makes the GitHub settings with `gh api` as `EntropyLogix`; the person hides "Packages".
- `questions/01-dev.md`, answer 2: no commit or push by agents. So the two push checks of "Done when" stay for the person after the merge.
- No contract point is changed.

## Sources

- `review/round-01/handoff.md`
- `review/round-01/audit-lead.md` (verdict `no findings`)
- `gh api repos/EntropyLogix/Billet`, `.../private-vulnerability-reporting`, `.../rulesets/28806449`, read again in this session: values as in the audit.
- `git status --short` in `/config/workspace/Billet-b92`; `Code:` matches the handoff.
