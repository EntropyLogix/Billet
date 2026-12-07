# Handoff: B114, round 02

## Summary

Test projects stay under `TMPDIR` without finding the checkout or registry above it.

## Changes

- Give each test project its own scratch root. An empty `.git` directory stops `blt`. A gitfile above it points to a missing directory, so Git stops there even if the path contains `:`.
- Remove the scratch root when its guard drops after a normal run. Keep projects on panic and where tests already keep them.
- Keep the exact `session one` refusal check, including the `Next:` line.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `blt` does not find the parent registry | `tests/cli.rs:189` creates a registry below the worktree's `tmp/`, finds it from a child and refuses to nest a second registry. |
| Git does not find the parent checkout (D1) | `tests/cli.rs:15170` passes with `TMPDIR` below `tmp/` and `workspace:colon` in the path. The test checks the refusal for a registry outside Git. A direct `git rev-parse --show-toplevel` probe with the same two boundaries reports `not a git repository` (exit 128). After `git init` in the child, it returns that child's path. |
| A clean run removes its scratch root (D2) | After `init_and_nested_discovery` in a fresh `TMPDIR`, `billet-tests` is empty. `tests/cli.rs:27` removes only the root owned by that guard; `tests/cli.rs:7684` still keeps projects when needed. |
| The check reads the message, not a word in a path | `tests/cli.rs:12463` compares the full refusal, with the expected skill path and `Next:` line. It passes with `workspace` in `TMPDIR`. |
| Full suite and README gates | Each full run passes 13 unit and 290 CLI tests. Format, Clippy and `git diff --check` pass. |

## Contract notes

None.

## Checks run

- With `CARGO_NET_OFFLINE=true`, `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets --quiet -- -D warnings`: pass.
- With `TMPDIR` unset, `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: pass.
- With `TMPDIR` set to a new `tmp/b114-workspace.*` directory, `cargo test --locked --quiet`: pass.
- With separate fresh scratch paths, `cargo test --locked --test cli --quiet init_and_nested_discovery -- --exact` and `cargo test --locked --test cli --quiet loop_closer_refuses_a_registry_outside_the_repository -- --exact`: pass.
- `git diff --check`: pass. After the probes, the worktree status lists only `tests/cli.rs`.
- Not verified outside Linux.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b114
Branch: b114-run-the-test-suite-with-scratch-files-under-project-tmp
Fingerprint: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff 65bdc5eeefef untracked e69de29bb2d1
