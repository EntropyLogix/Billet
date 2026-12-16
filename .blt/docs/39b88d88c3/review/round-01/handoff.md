# Handoff: B119, round 01

## Summary

blt-loop warns when the `blt` on PATH is older than the skill version. The
warning names that `blt` path and gives a `Next:` line to install blt of the
skill version or newer. The existing warning for a newer `blt` stays.

## Changes

- `src/loop/version.rs`: compares `blt --version` with the skill version in
  both directions. For an older `blt`, it prints the path of that `blt` and
  the install link.
- `tests/cli.rs`: the version warning test covers an older, the same and a
  newer `blt`, including the warning path, `Next:` line, stdout and exit
  codes for a success and a usage failure.
- `tests/loop_prompts/sandbox.rs` and five snapshot recipes: use
  `${VERSION}` in the same-version `blt --version` stubs so those cases
  stay quiet across package version changes.
- `README.md`: describes both version warnings.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Warn when `blt` on PATH is older than the skill | `src/loop/version.rs:146-181` runs `blt --version` on the resolved path and warns when the skill is newer. `tests/cli.rs:25171-25182` checks the exact two lines: the full `blt` path, both versions, and `Next: install blt 1.5.1 or newer: https://github.com/EntropyLogix/Billet#install`. |
| Same result with the warning | `tests/cli.rs:25176-25182` checks exit code 0, same stdout and warning on stderr. `tests/cli.rs:25219-25227` checks exit code 2, same stdout and warning before the usage error. |
| Older, same and newer `blt` tests | `tests/cli.rs:25160-25195` uses a blt 1.5.0 stub (older, warns about blt), the package version (same, empty stderr) and 1.5.2 (newer, warns that the skill is older). `tests/cli.rs:25276-25282` checks build and pre-release ordering. |
| Existing skill warning not changed | `tests/cli.rs:25183-25204` checks the same skill warning text, command, `HOME` fallback and README link; `tests/loop_prompts.rs:893-947` checks quoted reinstall commands. |
| Docs | `README.md:704-708` names both warning directions. |
| Gates | `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test --locked --quiet`, `git diff --check`: passed. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --quiet --all-targets -- -D warnings`: passed.
- `cargo test --locked --quiet`: passed (14, 45, 493 with 1 ignored, 22).
- `cargo +1.89 test --locked --quiet`: passed (same counts).
- `git diff --check`: passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b119
Branch: b119-warn-when-blt-is-older-than-the-blt-loop-skill
Fingerprint: HEAD b19c6a7374664ee89cd2dd25374d0a289cf2ea87 diff 4e91d871529c untracked e69de29bb2d1
