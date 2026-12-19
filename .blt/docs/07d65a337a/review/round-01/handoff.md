# Handoff: B214, round 01

## Summary

`packaging/release.sh` runs `cargo package` and `cargo publish` with `--target-dir target/package-check`. The README release guide uses the same target directory. A probe in a temporary directory showed that a source change after `cargo package` gives a new binary in the next `cargo test`.

## Changes

- `packaging/release.sh:83,116`: sets `package_target=target/package-check` and runs `cargo package --locked --target-dir "$package_target"`.
- `packaging/release.sh:150-152`: runs `cargo publish --locked --target-dir "$package_target"` and names the same command in both fallback messages.
- `README.md:594,603,610`: the release guide runs `cargo package` and `cargo publish` with `--target-dir target/package-check`.
- `tests/cli.rs:31548-31554`: `release_script_publishes_to_crates_io_after_the_release` shows the target directory for both commands. `tests/cli.rs:31571,31578,31601,31720` check the updated calls and messages.
- `.github/workflows/release.yml:49` stays `cargo package --locked`: it is the last step of the `test` job, and the `build` job has its own runner and `target`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Separate target directory for both commands | `tests/cli.rs:31548` `release_script_publishes_to_crates_io_after_the_release` asserts one `cargo package --locked --target-dir target/package-check` call and one `cargo publish --locked --target-dir target/package-check` call. `cargo test --locked --test cli release_script -- --quiet` exited 0: 12 passed. Source: `packaging/release.sh:116,151`. |
| Other places checked | `git grep -n "cargo package\|cargo publish" -- ':!.blt'`: `.github/workflows/release.yml:49` is the last step of the `test` job; the `build` job has its own runner and `target`. README lines 594, 603 and 610 are changed. `packaging/notes/v1.4.2.md:6` is a historical release note. |
| Probe with separate target directory | In `tmp/probe-fixed`: `cargo package --allow-dirty --quiet --target-dir target/package-check`, changed `src/main.rs` from `v1` to `v2`, then `cargo test --quiet` exited 0. The test asserted the binary prints `v2`, `target/debug/probe` printed `v2`, and `target/package` did not exist. |
| Probe without separate target directory | In `tmp/probe-bug`: `cargo package --allow-dirty --quiet`, changed `src/main.rs` from `v1` to `v2`, then `cargo test --quiet` exited 101 with `left: "v1"` and `right: "v2"`. `target/debug/probe.d` named `target/package/probe-0.1.0/src/main.rs`. Both probe directories are deleted. |

## Contract notes

none

## Checks run

- `sh -n packaging/release.sh`: exit 0
- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (unit 14, loop 83, cli 801 passed and 1 ignored, loop_prompts 23)
- `cargo +1.89 test --locked --quiet`: exit 0 (same counts)
- `blt-loop fingerprint`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b214
Branch: b214-build-the-cargo-package-check-in-its-own-target-directory
Fingerprint: HEAD 955eec355804cecbfb4d4b24694fff739a1aad87 diff b523b324bfdc untracked e69de29bb2d1
Change: 7fcb5697b98a595f5dd70ebfcffb529c308f9ba6
Change base: 955eec355804cecbfb4d4b24694fff739a1aad87
Change tree: 79cf675fcd30e45be8dad5892311b30245630491
