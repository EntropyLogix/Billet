# Archive: B43

## Work

- Documented release ownership, the generated GitHub release notes source, and a release checklist in `README.md`, and kept release actions with the person in `crew/roles/dev.md`.
- Added `packaging/check-release.sh` to check `Cargo.toml`, `Cargo.lock`, `README.md`, and an optional tag, with matching and mismatch tests in `tests/cli.rs`.
- Wired `packaging/check-release.sh` and `cargo package --locked` into `.github/workflows/release.yml`.

## Decisions

None.

## Rejected points

None.

## Commits

340c392 Clarify release procedure
acfcdac Record release procedure review

## Full documents

Full documents commit: 87e065448e49b20fc772e0186a88e752292664a9
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/2bd820/review/round-01/audit-lead.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/2bd820/review/round-01/decision.md'
git show '87e065448e49b20fc772e0186a88e752292664a9:.blt/docs/2bd820/review/round-01/handoff.md'
