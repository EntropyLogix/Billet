# Handoff: B111, round 01

## Summary

blt-loop warns when its version is older than blt or unknown. It still runs the command.

## Changes

- `.github/workflows/release.yml`: put `loop/VERSION` in Unix and Windows archives.
- `loop/install.sh`: save the version and source installer in each installed skill.
- `loop/bin/loop`: check the version and give one warning on stderr. Do not repeat it in child commands that the loop starts for its own work.
- `tests/cli.rs`: test both version sources, the warning, and the command result.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Version from a release | `.github/workflows/release.yml:93,105` writes the build version. `tests/cli.rs:19307,19364-19372` checks that the Unix installer keeps that version in all four skill copies, even when the binary has a different version. The release jobs did not run here. |
| Version from a clone | `tests/cli.rs:20126-20133` checks that all four skill copies have the package version and the source installer path. |
| Equal and newer skill | `tests/cli.rs:19991-19998` checks empty stderr for both. |
| Older skill, one warning, same result | `tests/cli.rs:19999-20025` checks exact stderr, same stdout, and the same exit codes (0 and 2). It checks numeric order for `1.9.0` and `1.10.0`. |
| Source present or gone | `tests/cli.rs:20004-20011,20027-20032` checks the source command first and the README link after the source installer is removed. |
| Missing version | `tests/cli.rs:20033-20040` checks `unknown` on stderr and unchanged stdout and exit code. |
| Pre-release and build versions | `tests/cli.rs:20042-20051` checks that build text does not affect order, `rc.10` is newer than `rc.9`, and a release is newer than its pre-release. |
| Homebrew caveats and PowerShell `Next:` | The diff leaves `packaging/homebrew/formula.sh` and `install.ps1` unchanged. The Unix release installer test also checks the Homebrew caveats. |

## Contract notes

The person chose to go on without a designer review.

## Checks run

- `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `sh -n` for both shell scripts, and `git diff --check`: passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: 13 library and 253 CLI tests passed on each toolchain.
- The tests that call `blt init` cannot use the project `tmp/` as `TMPDIR`: it is under an existing registry. The full suites used a new directory under `/config`, removed after the runs.

## Disputed

- A copy of `bin/loop` installed before B111 has no check and cannot warn until it is replaced. The `unknown` case is verified with the new `bin/loop` and no `VERSION` file. A first reinstall is needed for an old copy to gain the check.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b111
Branch: b111-warn-when-the-blt-loop-skill-is-older-than-blt
Fingerprint: HEAD ae680d88c1cbd57129d26482a00d19b34b280cf8 diff ba3569f479f1 untracked e69de29bb2d1
