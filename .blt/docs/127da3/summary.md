# Archive: B92

## Work

Repository made ready for outside pull requests. Added `CONTRIBUTING.md`, `SECURITY.md`, bug and idea issue forms, `config.yml` (blank issues off, security link), a pull request template, and a "Contributing" section in `README.md`. GitHub settings set with `gh api` and read back: only "Rebase and merge", delete branch after merge, Wiki off, private vulnerability reporting on, ruleset 28806449 on `main` (three `ci` checks, admin bypass). Gates passed. One audit round, no findings.

## Decisions

- Agents may set the GitHub settings with `gh api` as `EntropyLogix`. Reason: they need the owner's account.
- The person hides "Packages" alone. Reason: no API for it.
- Agents do not commit or push. Reason: the person does it after merge. So the community profile and the owner's direct push to `main` stay for the person to check.

## Rejected points

- Community profile check not verified: the files were not on `main` yet. Check with `gh api repos/EntropyLogix/Billet/community/profile` after the push.
- Direct push by the owner not verified: ruleset bypass is admin, always. The person's push shows it.

## Commits

0dd4a4e Prepare the repository for outside contributions
2b36b56 Close Prepare the repository for outside contributions (closing commit)

## Full documents

Full documents commit: 2b36b5622dcc528ce865a99d5aab57f3069c3c27
git show '2b36b5622dcc528ce865a99d5aab57f3069c3c27:.blt/docs/127da3/questions/01-dev.md'
git show '2b36b5622dcc528ce865a99d5aab57f3069c3c27:.blt/docs/127da3/review/round-01/audit-lead.md'
git show '2b36b5622dcc528ce865a99d5aab57f3069c3c27:.blt/docs/127da3/review/round-01/decision.md'
git show '2b36b5622dcc528ce865a99d5aab57f3069c3c27:.blt/docs/127da3/review/round-01/handoff.md'
git show '2b36b5622dcc528ce865a99d5aab57f3069c3c27:.blt/docs/127da3/sessions.jsonl'
