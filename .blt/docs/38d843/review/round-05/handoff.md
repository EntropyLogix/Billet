# Handoff: B23, round 05

## Summary

Reworked linked-worktree detection to use Git's stable plumbing and refuse every failed or ambiguous Git discovery without using the branch registry.

## Changes

- Replaced handwritten `.git`, `commondir`, and Git configuration parsing with `git -C` calls to `rev-parse` and `worktree list --porcelain`; Git environment variables are removed before each discovery call.
- Kept plain checkouts and submodule-style `.git` files independent of Git when `git-dir` equals `git-common-dir`, and preserved main-registry redirection, bare-repository refusals, missing-main refusals, and `init` refusal messages.
- Documented the Git 2.7 minimum and the Git-based discovery and refusal behavior in `README.md` and `SPEC.md`.
- Added coverage for Git failure, inherited `GIT_DIR`, plain checkout discovery without Git, bare configuration header comments in both bare layouts, and valid submodule-style discovery.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:430` `linked_worktree_uses_the_main_checkouts_registry` passed, including nested-path, CLI, JSON, MCP, and branch-copy protection assertions. `tests/cli.rs:589` and `tests/cli.rs:639` `linked_worktree_of_a_bare_repository_is_refused` and `linked_worktree_of_a_bare_repository_in_a_dot_git_directory_is_refused` passed, including `[core] # x` and `[core]; x` variants. `tests/cli.rs:686`, `tests/cli.rs:723`, `tests/cli.rs:766`, and `tests/cli.rs:788` passed for unlocatable, missing, and `init` refusals. `tests/cli.rs:824` `linked_worktree_refuses_when_git_cannot_run_and_ignores_inherited_git_dir` passed. `tests/cli.rs:853` `plain_checkout_discovery_does_not_need_git` passed. `tests/cli.rs:346` `git_boundary_stops_discovery_at_submodule` passed. `src/store.rs:137` `git_command`, `src/store.rs:174` `git_worktrees`, and `src/store.rs:202` `linked_worktree` contain the Git-based implementation and no source code reads `commondir` or Git configuration. |

## Checks run

- `cargo fmt --check` passed.
- `cargo clippy --all-targets -- -D warnings` passed.
- `cargo test --all` passed, with 11 unit tests, 57 CLI tests, and 0 doctests failing.
- `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD a1485d409f6585f88e00661b825b24ec3454cfa1 diff 758625a9d367 untracked e69de29bb2d1
