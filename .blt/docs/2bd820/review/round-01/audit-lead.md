# Audit: B43, round 01 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff: `HEAD 98907804f3217372f494b5fce10bf9ae0243d5bf diff dd6e0a196996 untracked e91101ee0eb6`.

## Findings

None.

## Verified claims

- Ownership is documented in `README.md:483-486` and `crew/roles/dev.md:8-9`. The developer prepares metadata and packaging; the person performs release, tagging and publication. The shared role rules still reserve releasing for people.
- `README.md:501-502` states that the repository has no changelog file and names `.github/workflows/release.yml` plus `gh release create --generate-notes` as the source of GitHub release notes. The workflow contains the matching command.
- `packaging/check-release.sh:13-37` checks the package version, the Billet package in the lockfile, the source install tag and an optional tag argument. A direct run with `sh packaging/check-release.sh 1.2.0 v1.2.0` passed; omitting the tag also passed and a tag without the `v` prefix failed.
- `release_metadata_check_matches_package_lock_readme_and_tag` at `tests/cli.rs:13340-13391` passed. It covers the matching case and rejects mismatched `Cargo.toml`, `Cargo.lock`, README and tag values.
- The release workflow invokes the check at `.github/workflows/release.yml:18-20` and runs `cargo package --locked` at line 26.
- The checklist at `README.md:488-498` contains formatting, Clippy, tests, package verification, issue sealing, release listing, tag and publication.
- `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` (11 unit tests and 153 CLI tests), `cargo package --locked --allow-dirty`, and `git diff --check` all passed in `/config/workspace/Billet-b43`.
- Mutants in an isolated copy were killed: inverted package comparison, inverted lockfile comparison, removed README check and inverted tag check each failed the release metadata test. Documentation mutants removing ownership, generated notes, checklist package verification, role restrictions and workflow invocation each failed the audit probe.

No other auditor report had started when `blt-crew status B43` was checked, so there were no additional points to reconcile.

## Not verified

None.
