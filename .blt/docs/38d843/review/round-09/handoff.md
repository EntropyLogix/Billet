# Handoff: B23, round 09

## Summary

Round 09 implements D1 of the round-08 decision: from a linked worktree, a
Git repository that exists only in the main checkout (an initialized
submodule, or a nested `git init` over a tracked directory) is neither a
registry nor a stop for the walk in the main checkout. The walk now skips
every directory at or below the outermost such repository on the path and
continues up to the main checkout, which is still the upper bound.

## Changes

- D1, `src/store.rs` `discover_linked`: the walk first collects the
  directories from the mapped start up to and including the main checkout,
  finds the outermost one (other than the main checkout) that has a `.git`,
  and looks for `.blt` only in the directories above it. The walk no longer
  stops at a `.git` below the main checkout and still never goes above the
  main checkout. Why every directory with a `.git` on that path exists only
  in the main checkout: `linked_worktree` takes the nearest ancestor of the
  current directory that has a `.git` as the worktree, so no directory
  between the current directory and the worktree root is a repository in
  the worktree.
- D1, `tests/cli.rs`: new CLI test
  `linked_worktree_ignores_repository_only_in_main_checkout` (line 559).
  Layout: main checkout `main` with `blt init --no-hooks`, one issue, and a
  tracked `lib/tracked.txt`, committed; linked worktree `wt`; then
  `git init` in `main/lib` (a repository that exists only in the main
  checkout; `wt/lib` is a plain tracked directory without `.git`).
  (a) `ready`, `list` and `check` in `wt/lib` use `main/.blt`.
  (b) After `blt init --no-hooks` and an issue in `main/lib`, `ready` and
  `list` in `wt/lib` still show only the main registry's issue, `check`
  still names `main/.blt`, and nothing under `main/lib/.blt` or `wt`
  changes (`tree_bytes_b23`).
- `SPEC.md` and `README.md`: unchanged. Neither describes where the walk in
  the main checkout stops; both say the main checkout's registry is used at
  the same path relative to the repository root, which still holds.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (a): `ready`/`list` in `wt/lib` show the main issue, `check` names `main/.blt` | `tests/cli.rs:593`, `tests/cli.rs:594`, `tests/cli.rs:595` (`check` equals `Registry: MAIN/.blt (the main checkout's; this is a linked worktree)\nregistry is clean\n`) |
| D1 (b): nested registry never used | `tests/cli.rs:602` and `tests/cli.rs:603` (`ready` and `list` contain the main issue and not "nested repository issue"), `tests/cli.rs:605` (`check` still names `main/.blt`) |
| D1 (b): nothing under `main/lib/.blt` or `wt` changes | `tests/cli.rs:606`, `tests/cli.rs:607` |
| Current code fails case (a) | Run with the round-08 `discover_linked`: `cargo test -q --test cli linked_worktree_ignores_repository_only_in_main_checkout` → FAILED, panicked at `tests/cli.rs:85` (`["ready"] failed: blt: no .blt registry in the main checkout .../main; ...`), i.e. the `ready` call at line 593 |
| Mutant `if dir == main { break; }` on the round-08 code fails case (b) | Same command → FAILED, panicked at `tests/cli.rs:602` (`ready` used `main/lib/.blt`) |
| Mutant of the fix: skip removed (`.map_or(0, \|_\| 0)`) | `cargo test -q --test cli linked_worktree` → 5 passed, 1 failed: the new test at `tests/cli.rs:602` |
| Mutant of the fix: `dir != &main` removed from the `rposition` guard | Same command → 3 passed, 3 failed (`linked_worktree_cli_and_mcp_use_main_registry`, `linked_worktree_ignores_repository_only_in_main_checkout`, `crew_linked_worktree`), all at `tests/cli.rs:85` |
| Protected behaviour still works | `linked_worktree_finds_a_nested_registry_at_the_same_path`, `linked_worktree_never_uses_registry_above_main_checkout`, `git_boundary_stops_discovery`, `separate_git_dir_and_submodule_keep_plain_discovery` pass in the full run below |

All mutants were applied to a copy of `src/store.rs` and reverted; the
final file is the fix described above.

## Checks run

In `/config/workspace/Billet-b23`, after the last edit:

- `cargo fmt --check` → exit 0.
- `cargo clippy --all-targets -- -D warnings` → exit 0, no warnings.
- `cargo test --all` → exit 0: unit tests 11 passed; `src/main.rs` 0;
  `tests/cli.rs` 55 passed (54 in round 08 plus the new test); doc tests 0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b23
Branch: b23-worktree-registry
Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff b55c63661a80 untracked e69de29bb2d1
