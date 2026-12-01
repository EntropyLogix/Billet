# Handoff: B22, round 04

## Summary

Implemented `D1` from round-03 decision: stripped `\r` with `tr -d '\r'` when reading `Cargo.toml` in `.github/workflows/release.yml`, and extended `release_metadata_matches_package_version_and_tag_check` in `tests/cli.rs` to run the tag-check script in a temporary directory containing a CRLF `Cargo.toml` and verify that removing `tr -d '\r'` fails on Unix.

## Changes

- `.github/workflows/release.yml:21` — read `Cargo.toml` through `tr -d '\r'` before `sed` (`version=$(tr -d '\r' < Cargo.toml | sed -n 's/^version = "\(.*\)"$/\1/p' | head -n 1)`).
- `tests/cli.rs:13801-13839` — moved `version` above the CRLF checks, added a temporary directory (`dir("release-crlf")`) with CRLF `Cargo.toml` passed to `check_release_metadata`, and added a `#[cfg(unix)]` negative check (`without_cr_strip`) verifying that omitting `tr -d '\r'` fails against the CRLF `Cargo.toml`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `D1`: LF `Cargo.toml` and LF `release.yml` tag check | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13803`, result `ok`) |
| `D1`: CRLF `release.yml` parsing | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13805-13807`, result `ok`) |
| `D1`: CRLF `Cargo.toml` in temporary directory with `tr -d '\r'` in `release.yml` | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13809-13820`, result `ok`) |
| `D1`: mutant killing — removing `tr -d '\r'` fails against CRLF `Cargo.toml` | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13822-13839`, result `ok`); temporary mutation of `.github/workflows/release.yml:21` without `tr -d '\r'` failed `cargo test --locked --test cli release_metadata_matches_package_version_and_tag_check` (exit 101, panicked at `tests/cli.rs:13820:6`: `tag check script rejected v1.2.0: tag v1.2.0 does not match Cargo.toml version `) before restoring line 21 |
| `D1`: existing negative checks (stale README tag, removed step, weakened `exit 0`, stale `Cargo.lock`) | `release_metadata_matches_package_version_and_tag_check` (`tests/cli.rs:13845-13874`, result `ok`) |

## Checks run

- `cd /config/workspace/Billet-b22 && cargo fmt --check` -> exit 0
- `cd /config/workspace/Billet-b22 && cargo clippy --locked --all-targets -- -D warnings` -> exit 0
- `cd /config/workspace/Billet-b22 && cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` -> exit 0
- `cd /config/workspace/Billet-b22 && GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null cargo test --locked` -> exit 0 (`11 passed; 0 failed` unit in `src/lib.rs`, `0` in `src/main.rs`, `153 passed; 0 failed` in `tests/cli.rs` including `release_metadata_matches_package_version_and_tag_check`, `0` doc-tests)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b22
Branch: b22-release-metadata-check
Fingerprint: HEAD bf47a871fce205d57fd994bd062c2723fc6b2c74 diff 39bb6ea3fa6e untracked e69de29bb2d1
