# Handoff: B23, round 10

## Summary

Round 10 implements D1 and D2 of the round-09 decision with tests only; no
product code changed (`src/store.rs` is byte-identical to round 09 after the
mutant runs were reverted). Two new CLI tests pin the linked-worktree walk
in the main checkout: an initialized submodule whose `.git` is a file, and
two nested repositories that exist only in the main checkout. Each test
kills the mutant the decision names.

## Changes

- D1, `tests/cli.rs` `linked_worktree_ignores_submodule_only_in_main_checkout`
  (new, line 622): a source repository is added with
  `git -c protocol.file.allow=always submodule add` as `main/lib` after
  `blt init --no-hooks` and an issue in `main`, all committed; linked
  worktree `wt`, whose `wt/lib` is an empty directory without `.git`; then
  `blt init --no-hooks` and an issue in `main/lib`. From `wt/lib`,
  `ready`/`list` show the main registry's issue and not the submodule's,
  `check` names `main/.blt`, and `main/lib/.blt` and `wt` are unchanged.
- D2, `tests/cli.rs`
  `linked_worktree_ignores_nested_repositories_only_in_main_checkout` (new,
  line 667): `main` tracks `a/b/f`, `blt init --no-hooks`, an issue,
  committed; linked worktree `wt`; then `git init` + `blt init --no-hooks`
  + an issue in `main/a`, and `git init` in `main/a/b`. From `wt/a/b`,
  `ready`/`list` show the main registry's issue and not `main/a`'s, `check`
  names `main/.blt`, and `main/a/.blt` and `wt` are unchanged.
- Shared test helpers (no behaviour change):
  `sees_only_main_registry` (line 589) holds the `ready`/`list`/`check`
  assertions, and `add_linked_worktree` (line 606) runs
  `git worktree add -q -b feature`. The existing
  `linked_worktree_ignores_repository_only_in_main_checkout` now uses both
  instead of its inline copies; its assertions are the same.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 layout | `tests/cli.rs:651` `lib.join(".git").is_file()`; `tests/cli.rs:652-654` `wt/lib` is a directory without `.git` and with no entries |
| D1 `ready`/`list` show main issue, never the submodule's | `tests/cli.rs:660` → `sees_only_main_registry`, asserts at `tests/cli.rs:592` (contains "main checkout issue") and `tests/cli.rs:593` (does not contain "submodule issue") |
| D1 `check` names `main/.blt` | `tests/cli.rs:597` exact output `Registry: <main>/.blt (the main checkout's; this is a linked worktree)` / `registry is clean` |
| D1 nothing under `main/lib/.blt` or `wt` changes | `tests/cli.rs:661` and `tests/cli.rs:662` (`tree_bytes_b23` before/after) |
| D1 mutant `src/store.rs:360` `dir.join(".git").exists()` → `dir.join(".git").is_dir()` | Applied with `sed`, `cargo test --test cli linked_worktree`: only `linked_worktree_ignores_submodule_only_in_main_checkout` FAILED (7 passed, 1 failed), panic at `tests/cli.rs:592:9` with `["ready"]: B1 P2 submodule issue`, i.e. `wt/lib` read `main/lib/.blt`. Reverted. |
| D2 layout | `tests/cli.rs:685-687` `wt/a/b/f` is a file, `wt/a` and `wt/a/b` have no `.git` |
| D2 `ready`/`list` show main issue, never `main/a`'s | `tests/cli.rs:691` → `sees_only_main_registry`, asserts at `tests/cli.rs:592` and `tests/cli.rs:593` (does not contain "outer nested issue") |
| D2 `check` names `main/.blt` | `tests/cli.rs:597` via `tests/cli.rs:691` |
| D2 `main/a/.blt` and `wt` unchanged | `tests/cli.rs:692` and `tests/cli.rs:693` |
| D2 mutant `src/store.rs:360` `.rposition(` → `.position(` | Applied with `sed`, `cargo test --test cli linked_worktree`: only `linked_worktree_ignores_nested_repositories_only_in_main_checkout` FAILED (7 passed, 1 failed), panic at `tests/cli.rs:592:9` with `["ready"]: B1 P2 outer nested issue`, i.e. `wt/a/b` read `main/a/.blt`. Reverted. |
| No product change | This round edited only `tests/cli.rs`; each mutant was applied to `src/store.rs` and reverted by copying back a copy taken before the first mutant; afterwards `src/store.rs:360` reads `.rposition(\|dir\| dir != &main && dir.join(".git").exists())` and `git diff --stat -- src/store.rs` shows 298 insertions, as before the mutant runs |
| Existing tests pass | `cargo test --all` below: all suites ok |

## Checks run

All in `/config/workspace/Billet-b23`, after the last edit:

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -- -D warnings`: finished with no warnings.
- `cargo test --all`: exit 0; `src/lib.rs` unit tests 11 passed, `src/main.rs`
  0, `tests/cli.rs` 57 passed (55 in round 09 plus the 2 new tests), doc
  tests 0; 0 failed, 0 ignored.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b23
Branch: b23-worktree-registry
Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff d3fd3eecad35 untracked e69de29bb2d1
