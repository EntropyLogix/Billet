# Archive: B22

## Work

- Bumped the package version to `1.2.0` in `Cargo.toml`, `Cargo.lock`, and `README.md`.
- Updated `.github/workflows/release.yml` to strip CR from `Cargo.toml` in its tag check, and added a release metadata and CRLF tag-check test in `tests/cli.rs`.
- Sealed closed issues for release `1.2.0`.

## Decisions

- Require an automated test for the `README.md` install tag and `.github/workflows/release.yml` tag-check step, instead of manual checks, so stale tags or removed workflow checks fail tests.
- Keep `git tag v1.2.0`, `blt release 1.2.0`, and closing `B22` with the person after code acceptance, because the developer role does not create tags or run releases.

## Rejected points

None.

## Commits

78433cd Prepare release 1.2.0
9b8bdfd Add release metadata check and CRLF tag handling
fd55eab Close release 1.2.0 issue
621ec05 Release 1.2.0

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-01/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-02/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-02/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-02/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-03/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-03/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-03/handoff.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-04/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-04/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/50581f/review/round-04/handoff.md'
