# Handoff: B114, round 01

## Summary

Test projects do not find the checkout or registry above their scratch root.

## Changes

- Place CLI test projects under a new root for each test run. An empty `.git` directory stops `blt`. Set `GIT_CEILING_DIRECTORIES` to that root for test commands so Git does not search above it.
- Check the full `session one` error, including its exact `Next:` line, instead of looking for `work` anywhere in the output.
- Change only `tests/cli.rs`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `blt` does not see the parent registry | With `TMPDIR` in the checkout, `tests/cli.rs:201` creates its own registry, finds it from a child directory, and still refuses a nested `init`. |
| Git does not see the parent checkout | In the same run, `tests/cli.rs:15182` checks that a scratch project with no Git repo is reported as outside Git. |
| The refusal checks the message, not a word in a path | `tests/cli.rs:12450` checks the full error and passes with `workspace` in `TMPDIR`. |
| Both full test runs and the README gates pass | Both runs pass 13 unit tests and 290 CLI tests. Format, Clippy and `git diff --check` pass. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: pass.
- `CARGO_NET_OFFLINE=true cargo clippy --locked --all-targets --quiet -- -D warnings`: pass.
- `env -u TMPDIR CARGO_NET_OFFLINE=true cargo test --locked --quiet`: pass.
- `TMPDIR=/config/workspace/Billet-b114/tmp/b114-workspace.95h9SU CARGO_NET_OFFLINE=true cargo +1.89 test --locked --quiet`: pass. The scratch directory was removed after the run. `git status --short` showed only `tests/cli.rs`.
- `git diff --check`: pass.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b114
Branch: b114-run-the-test-suite-with-scratch-files-under-project-tmp
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 595a87784278 untracked e69de29bb2d1
