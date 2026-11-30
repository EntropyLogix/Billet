# Audit: B23, round 04 (lead)

## Verdict

accepted — D1 and D2 from round 03 done; no new findings.

## Code state

The installed crew's `Code:` line says CHANGED because it computes the fingerprint in the main checkout (crew before B21 is installed). `blt-crew fingerprint` in `/config/workspace/Billet-b23` at the start and at the end of the audit: `HEAD a1485d409f6585f88e00661b825b24ec3454cfa1 diff e69de29bb2d1 untracked e69de29bb2d1` — matches the handoff; the work is committed as `a1485d4` on top of `main` (`575263d`), with a clean working tree.

## Findings

None.

## Verified claims

- Gates in the worktree: `cargo test --locked` → 11 + 55 passed; `cargo fmt --all -- --check` → exit 0; `cargo clippy --locked --all-targets -- -D warnings` → no warnings.
- D1: `git diff main..HEAD -- src tests crew | grep -cE '^\+\s*(//|#[^!\[])'` → 0. The renamed test `git_boundary_stops_discovery_at_submodule` and helper `committed_registry_with_linked_worktree` are at `tests/cli.rs:331` and `:377`.
- D2: `git merge-base --is-ancestor main HEAD` → 0; fingerprint computed in the worktree after the rebase, as required.
- B21 tests changed by B23: `crew_linked_worktree` now expects `claimed` when the worktree's `blt` reads the issue (B23 redirects it to the main registry), and the bare/unregistered cases no longer run `init` in the linked worktree (B23 refuses it). The B21 guarantees are still protected: in a fresh copy, crew mutants "no redirect", "`blt` without `cd Root`", "fingerprint in Root" and "dev records nothing" are all killed (`crew_linked_worktree`, the last also `crew_review_loop`); no `/tmp/.blt` was created.

## Not verified

- Nothing. (Auditor 2's finding 2-1, a `[core]` header followed by a comment, was not covered by my probes; I confirmed it when merging the reports — see the decision.)
