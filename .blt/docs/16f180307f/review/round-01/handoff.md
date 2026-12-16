# Handoff: B168, round 01

## Summary

blt-loop finds the registry through `blt check --json`. It has no linked-worktree lookup of its own and all commands that need the registry use this lookup. `blt` discovery now also refuses a linked worktree when the common config is bare and the worktree sets `core.bare=false`, and it keeps the newline path case.

## Changes

- `src/loop/issue.rs:126`: `locate` runs `blt check --json`, reads `registry`, and sets `root` to its parent. `blt_dir` is set only when `BLT_DIR` is set and not empty. Removed the Git lookup, `find_registry`, and the old unit test for it. `load_for_acceptance` (`src/loop/issue.rs:350`) uses the same lookup. The plain no-registry refusal keeps the old message.
- `src/loop/sync.rs:1745`, `src/loop/sync/contribute.rs:1531`: use `issue::locate`.
- `src/store.rs:279`: `rev-parse` calls are separate, and `git worktree list --porcelain -z` keeps the non-`-z` fallback. `src/store.rs:414` checks `core.bare` in the main worktree so the `core.bare=false` linked worktree case is refused.
- `README.md`, `loop/README.md`: state that blt-loop asks `blt` for the registry.
- Tests: added the two failure cases, the `rev-parse --show-toplevel` failure case, a main path ending in a newline, and a folder outside Git without `BLT_DIR`. Removed `loop_git_registry_empty_ref`, which asserted the old lookup's `git symbolic-ref` stderr, and removed the old lookup's Git-stderr expectations from the registry tests.
- `tests/loop_prompts`: the stub passes `blt check --json` to the real `blt`, and the sandbox no longer puts a broken `.git` file above the case root.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Registry through `blt`; root is the registry folder; `BLT_DIR` | `src/loop/issue.rs:126` runs `blt check --json`. `tests/cli.rs:10020`, `tests/cli.rs:10363`, and `tests/snapshots/loop/dev/checkout` pass. |
| No lookup of its own; all registry commands use this lookup | `src/loop/issue.rs:126`, `src/loop/sync.rs:1745`, `src/loop/sync/contribute.rs:1531`. `loop_lookup_commands` at `tests/cli.rs:8294` lists every top-level command that uses the registry. `tests/cli.rs:24040` checks one `blt check --json` call for multi-ID close. |
| Main moved without repair | `tests/cli.rs:10363` runs all listed commands; each exits 2 with empty stdout and leaves linked and moved main trees unchanged. |
| `git rev-parse --show-toplevel` fails | `tests/cli.rs:10383` runs all listed commands with a Git shim; each exits 2 with empty stdout, the `blt` refusal, and unchanged files. |
| `core.bare=false` in linked worktree, `core.bare=true` in common config | `tests/cli.rs:10431` runs all listed commands; each exits 2 with empty stdout and leaves source, parent, and linked trees unchanged. `tests/cli.rs:1296` also checks `blt ready` and `blt init` refuse. |
| Main checkout, working linked checkout, `BLT_DIR`, folder outside Git keep results | `tests/cli.rs:10091`, `tests/cli.rs:10020`, `tests/cli.rs:10521`, `tests/cli.rs:10495`, and `tests/snapshots/loop/dev/checkout` pass. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0; 660 passed, 1 ignored on Rust 1.100.0, Linux, Git 2.43.0.
- `cargo +1.89 test --locked --quiet`: exit 0; 660 passed, 1 ignored on Rust 1.89.0.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b168
Branch: b168-find-the-project-in-blt-loop-through-blt
Fingerprint: HEAD f10a5eb6dc78388a62afbcea673309903b0fdcf0 diff e3cf372961a6 untracked e69de29bb2d1
Change: 39a04b6b7af068a3b4c2b3045ac7a2135107740a
Change base: f10a5eb6dc78388a62afbcea673309903b0fdcf0
Change tree: 5ffc20f545219c55bc9a8e9ea18cf56adcd54608
