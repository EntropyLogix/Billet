# Handoff: B43, round 01

## Summary

Release ownership and checks are now explicit. The developer prepares release metadata and packaging; the person performs sealing, tagging and publication after review.

## Changes

- Added `packaging/check-release.sh VERSION [TAG]` and wired it into the release workflow.
- The check validates the `Cargo.toml` and `Cargo.lock` package versions, the source install tag in `README.md`, and an optional release tag.
- Added a release packaging check with `cargo package --locked` to the release workflow.
- Documented release ownership, the generated GitHub changelog source, and a release checklist in `README.md`.
- Updated the developer role text to keep release actions with the person unless explicitly authorized.
- Added matching and mismatch coverage for package versions, README, lockfile and tag in `release_metadata_check_matches_package_lock_readme_and_tag`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Release ownership is documented | `README.md:483-486` assigns preparation to the developer and sealing, tagging and publication to the person; `crew/roles/dev.md:8-9` keeps commit, tag and release actions person-controlled. |
| Changelog source is explicit | `README.md:501-502` states that there is no changelog file and that the workflow uses `gh release create --generate-notes`. |
| Metadata and tag check is automated | `packaging/check-release.sh:13-37` validates package, lockfile, README and optional tag; `.github/workflows/release.yml` invokes it in the test job. |
| Mismatch cases are tested | `tests/cli.rs:13340-13391`, `release_metadata_check_matches_package_lock_readme_and_tag`, passes the matching case and rejects mismatched tag, package version, README and lockfile. |
| Release checklist is documented | `README.md:488-498` lists format, Clippy, tests, package verification, issue sealing, release listing, tag and publication. |

## Checks run

- `cargo fmt --check` — passed.
- `cargo clippy --locked --all-targets -- -D warnings` — passed.
- `cargo test --locked` — passed: 11 unit tests, 153 CLI tests, 0 failures.
- `cargo package --locked --allow-dirty` — passed; package `billet v1.2.0` verified.
- `sh packaging/check-release.sh 1.2.0 v1.2.0` — passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b43
Branch: b43-release-procedure
Fingerprint: HEAD 98907804f3217372f494b5fce10bf9ae0243d5bf diff dd6e0a196996 untracked e91101ee0eb6
