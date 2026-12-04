# Archive: B69

## Work

Release 1.4.0 was prepared. The version is 1.4.0 in `Cargo.toml`, `Cargo.lock` and README. `packaging/notes/v1.4.0.md` tells that `blt recall --json` with no topic now gives `{topic,value}` objects, and `release.yml` puts the notes before the generated ones. `release.yml` runs by hand on `main` as a trial that publishes nothing. New script `packaging/release.sh VERSION`: checks the tools, `gh` login, a clean `main` not behind `origin`, the version and the tag; runs the gates; asks, pushes `main` and waits for CI; runs the trial; seals with `blt release`, commits and tags; asks, pushes `main` and the tag, waits for the release; prints `Next:` for the archive. README describes the script and what to do when the tag run fails.

## Decisions

- The developer prepares; the person runs the script after the issue is closed, so `blt release` also seals this issue.

## Rejected points

- An empty `Next: blt-loop archive` for a release with no issues: not in the contract.
- The seal commit and the local tag stay when the person answers `n` at the push: the contract says only "ask, then push".

## Commits

e48deb2 Release 1.4.0

## Full documents

Full documents commit: 3b454b5c2cea83e0f46a664f594838c3f56d9ab2
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-01/audit-2.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-01/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-01/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-01/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-02/audit-2.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-02/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-02/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-02/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-03/audit-2.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-03/audit-lead.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-03/decision.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/review/round-03/handoff.md'
git show '3b454b5c2cea83e0f46a664f594838c3f56d9ab2:.blt/docs/5b3a08/sessions.jsonl'
