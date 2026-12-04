# Handoff: B78, round 01

## Summary

The package is named `blt` and has crates.io metadata and an `include` list. The README gives `cargo install --locked blt`. `packaging/release.sh` stops in Check when there is no crates.io token. After the GitHub release, it asks, then runs `cargo publish --locked`. When the publish fails, it keeps the tag and release, and prints the command to run again. New tests cover the token check and the publish step. Nothing is committed.

## Changes

- `Cargo.toml`: `name = "blt"`; `[lib] name = "billet"` and `[[bin]] name = "blt"` did not change. New: `repository`, `homepage`, `readme`, 5 `keywords`, 2 `categories`, and `include = ["/src/**", "/README.md", "/SPEC.md", "/LICENSE", "/licenses/**"]`.
- `Cargo.lock`: the root package name is now `blt` (written by cargo).
- `packaging/check-release.sh`: reads the lock version of the package `blt`, not `billet`.
- `packaging/release.sh`: a token check after the `gh auth status` check (`CARGO_REGISTRY_TOKEN` not empty, or `${CARGO_HOME:-$HOME/.cargo}/credentials.toml` is a file). A new step "Publish to crates.io" after `gh release view`: `ask`, then `cargo publish --locked`. When it fails: `fail "cargo publish failed; $tag and its release stay; on $tag, run again: cargo publish --locked"`.
- `README.md`: `cargo install --locked blt` in Install and in Installation details. The `--git --tag v1.4.1` line stays. The release steps name the token in step 1 and the new step 7 (publish); `Next:` is now step 8. A new paragraph says what to do when the publish fails.
- `SPEC.md`: the package and binary are `blt`, the library is `billet`. The old text said the package is `billet`.
- `tests/cli.rs`: `extract_lock_version` looks for `name = "blt"`. `release_script_refuses_before_network` runs with its own `HOME`, without `CARGO_HOME`, and with a token by default, and has 3 new token cases. The `release_run` tests get their own `HOME` and a token. The cargo stub fails on `publish` when `state/publish-fails` exists. There are 2 new tests.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. `name = "blt"`, lib `billet`, bin `blt` | `Cargo.toml` diff; `cargo publish --locked --dry-run --allow-dirty` printed `Verifying blt v1.4.1` and `Compiling blt v1.4.1`; `use billet::` in tests still builds (`cargo test --locked`: 209 + 11 passed) |
| 1. `repository`, `homepage`, `readme`, keywords (5), categories | `Cargo.toml` diff; the dry run gave no metadata warning. `homepage` is the README anchor (see Disputed) |
| 1. `include` only src, README, SPEC, LICENSE, licenses | `cargo package --locked --list --allow-dirty`: only `src/*` (17), `licenses/*` (5), `README.md`, `SPEC.md`, `LICENSE`, and the files cargo makes (`Cargo.toml`, `Cargo.toml.orig`, `Cargo.lock`, `.cargo_vcs_info.json`) |
| 1. `cargo publish --dry-run` passes | `cargo publish --locked --dry-run --allow-dirty`: exit 0, `Packaged 29 files`, `aborting upload due to dry run` |
| Lock check follows the new name | `sh packaging/check-release.sh 1.4.1 v1.4.1` → `release check: 1.4.1`; `tests/cli.rs:17638` `release_metadata_check_matches_package_lock_readme_and_tag` (the wrong lock version gives `Cargo.lock`) and `tests/cli.rs:18669` `extract_lock_version` pass |
| 2. README `cargo install --locked blt`; `--git --tag` stays | `README.md:37`, `README.md:110`; `release_metadata_matches_package_version_and_tag_check` passes (it needs the `--git --tag v1.4.1` line) |
| 3. Stop without a token, before any change | `tests/cli.rs:17912`: no token → exit 1, the message, calls only `gh auth status\n` (no cargo, no push). Empty `CARGO_REGISTRY_TOKEN` → same. `~/.cargo/credentials.toml` in `HOME` → goes on to `cargo fmt --check` |
| 3. After tag push and release: ask, then `cargo publish --locked` | `tests/cli.rs:18312` `release_script_publishes_to_crates_io_after_the_release`: the prompt `Publish vX to crates.io? [y/N] `; in the calls, `gh release view` < `cargo publish --locked` < `blt list`; one publish; `Next:` after it |
| 3. A failed publish keeps the tag and release, and prints the command | `tests/cli.rs:18336` `release_script_keeps_the_tag_when_the_publish_fails`: exit 1, the message with `cargo publish --locked`, no `Next:`, the calls end with `cargo publish --locked`, no `gh release delete`, the tag is in the local repo and on origin (2 ls-remote lines) |
| 4. Tests as for the other steps | The 2 new tests use `release_run` and the stubs, as the rerun tests do. Mutation: with the token check and the publish step removed from `release.sh`, 4 tests failed (`..._keeps_the_tag_...`, `..._publishes_to_crates_io_...`, `..._refuses_before_network`, `..._reruns_jobs_with_no_runner`); with the change back, all 15 `release_` tests pass |
| First publish is 1.4.2 | Not done here: the version stays 1.4.1. The person bumps it in the release commit, as in `4b96146 Release 1.4.1` |

## Contract notes

## Checks run

- `cargo fmt --check` → exit 0
- `cargo clippy --locked --all-targets -q -- -D warnings` → exit 0, no output
- `cargo test --locked -q` → exit 0: 11 + 209 passed, 0 failed
- `cargo publish --locked --dry-run --allow-dirty` → exit 0. One warning: `ignoring test cli as tests/cli.rs is not included in the published package`. This is expected, because the contract `include` has no `tests/`.
- `sh packaging/check-release.sh 1.4.1 v1.4.1` → `release check: 1.4.1`

## Disputed

- `homepage`: with the same URL as `repository`, cargo gives the warning `cargo::redundant_homepage` ("`package.homepage` is redundant with `package.repository`"). So `homepage` is `https://github.com/EntropyLogix/Billet#readme`.
- `include` patterns start with `/`. Without it, `README.md` also took `loop/README.md`, because cargo reads the patterns as gitignore patterns (seen in `cargo package --list`). The files in the list are the ones the contract names.
- The token check reads `${CARGO_HOME:-$HOME/.cargo}/credentials.toml`. This is `~/.cargo/credentials.toml` when `CARGO_HOME` is not set, and it is the file cargo itself reads when `CARGO_HOME` is set. An empty `CARGO_REGISTRY_TOKEN` counts as missing.
- When the person answers no to the publish question, the script stops with the `ask` message (`stopped: ... not confirmed`), as at the other questions. The README paragraph gives the command to run later. No test covers this, because the test runner answers `y` to every question.
- A failed publish ends the script with exit 1 before `Next:`. The README says to run `cargo publish --locked` on the tag, then `blt-loop archive ID...`.
- `SPEC.md` changed because it said the package is named `billet`.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b78
Branch: b78-publish-blt-to-crates-io
Fingerprint: HEAD 8fc26941b12266b1b36b73d7dd0b3638635ad41e diff cc4c1a9e3a61 untracked e69de29bb2d1
