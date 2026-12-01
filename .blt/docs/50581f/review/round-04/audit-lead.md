# Audit: B22, round 04 (lead)

## Verdict

no findings

## Code state

`Code:  matches the handoff (HEAD bf47a871fce205d57fd994bd062c2723fc6b2c74 diff 39bb6ea3fa6e untracked e69de29bb2d1)` in `/config/workspace/Billet-b22` (branch `b22-release-metadata-check`).

## Findings

None.

## Verified claims

- **Diff scope (`/config/workspace/Billet-b22`):** `git status --short` and `git diff --stat main` show edits only in `.github/workflows/release.yml` (line 21 adds `tr -d '\r' < Cargo.toml |` before `sed`) and `tests/cli.rs` (+308 lines, no comments added).
- **Previous decision (`round-03/decision.md` `D1`):**
  - `.github/workflows/release.yml:21` strips `\r` before parsing `Cargo.toml` (`version=$(tr -d '\r' < Cargo.toml | sed -n 's/^version = "\(.*\)"$/\1/p' | head -n 1)`).
  - `tests/cli.rs:13809-13839` runs `check_release_metadata` against a temporary directory containing a CRLF `Cargo.toml` and CRLF `release.yml`, and on Unix verifies that removing `tr -d '\r'` causes `check_release_metadata` to return `Err`.
- **Release metadata and dependencies:** `Cargo.toml:3` (`version = "1.2.0"`), `Cargo.lock:7` (`billet` `"1.2.0"`), and `README.md:103` (`--tag v1.2.0`) all match; no stale `1.1.0` references remain outside the test constant in `tests/cli.rs:13840-13843`; all 14 dependencies of `B22` are closed and `blt check` reports `registry is clean`.
- **Gates run in `/config/workspace/Billet-b22`:**
  - `cargo fmt --check` -> exit 0.
  - `cargo clippy --locked --all-targets -- -D warnings` -> exit 0.
  - `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` -> exit 0.
  - `GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null cargo test --locked` -> exit 0 (`11 passed` unit tests in `src/lib.rs`, `0` in `src/main.rs`, `153 passed` in `tests/cli.rs` including `release_metadata_matches_package_version_and_tag_check`, `0` doc-tests).
- **Packaging and CRLF probe in temporary copy (`/config/workspace/Billet/tmp/b22-audit-r4`, deleted after run):**
  - `cargo package --locked --allow-dirty` -> exit 0 (`Packaging billet v1.2.0`, `Verifying billet v1.2.0`).
  - Converting both `Cargo.toml` and `.github/workflows/release.yml` to `\r\n` on disk and running `cargo test --locked --test cli release_metadata_matches_package_version_and_tag_check` -> exit 0 (`1 passed; 0 failed`).
- **Mutants run in temporary copy (`/config/workspace/Billet/tmp/b22-audit-r4`, deleted after run):**
  - M1 (stale `--tag v1.1.0` in `README.md`): killed (`README install tag v1.1.0 does not match v1.2.0`).
  - M2 (remove tag-check step from `.github/workflows/release.yml`): killed (`release.yml test job lacks tag-matching check step`).
  - M3 (weaken condition to `[ -n "$GITHUB_REF_NAME" ]` while keeping `Cargo.toml`, `GITHUB_REF_NAME`, `exit 1`): killed (`tag check script did not reject v0.0.0 as expected`).
  - M4 (drop leading `v` check via `[ "$version" = "${GITHUB_REF_NAME#v}" ]`): killed (`tag check script accepted tag without leading v: 1.2.0`).
  - M5 (remove `tr -d '\r'` from `.github/workflows/release.yml:21`): killed at `tests/cli.rs:13820` (`tag check script rejected v1.2.0: tag v1.2.0 does not match Cargo.toml version`).
  - M6 (change `tr -d '\r'` to `tr -d '\t'` in `.github/workflows/release.yml:21`): killed at `tests/cli.rs:13820` (`tag check script rejected v1.2.0: tag v1.2.0 does not match Cargo.toml version`).
  - M7 (drop `needs: test` from `build` job in `.github/workflows/release.yml`): killed (`release.yml build job does not depend on test`).
  - M8 (set `Cargo.toml` and `Cargo.lock` to `1.1.0` while `README.md` stays `v1.2.0`): killed (`README install tag v1.2.0 does not match v1.1.0`).

## Not verified

- `git tag v1.2.0`, `blt release 1.2.0`, and closing `B22` belong to the person after acceptance (standing decision from round 01).
- Live execution of `.github/workflows/release.yml` on GitHub Actions `windows-latest` runner.
