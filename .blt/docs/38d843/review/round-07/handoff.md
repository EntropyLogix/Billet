# Handoff: B23, round 07

## Summary

B23 now lives only on branch `b23-worktree-registry` in `/config/workspace/Billet-b23`, as uncommitted changes on top of the current `main` (85142e9). A checkout is treated as a linked worktree only when Git reports a Git directory different from its common directory, so `--separate-git-dir` and submodule checkouts keep plain discovery and `init`. Refusals are tested and mutation-checked; a `.git` file Git cannot resolve is no longer called a linked worktree. One part of D1 is disputed: Git has no record of the main checkout of a `--separate-git-dir` repository, so its linked worktrees are still refused.

## Changes

- D1: `src/store.rs` `linked_worktree` (:245) runs `git rev-parse --show-toplevel --git-dir --git-common-dir` once and returns `None` (plain discovery) when the Git directory equals the common directory (:286). Paths from Git are canonicalized. The main checkout is located when the first `git worktree list --porcelain` entry is non-bare and its `.git` is the common directory; otherwise the linked worktree is refused as `Unlocated`, naming the path Git lists. The `main == show_top` comparison is gone. The linked-worktree-of-`--separate-git-dir` part is disputed (below).
- D2: `tests/cli.rs` adds tests for bare repositories in both layouts, a missing Git executable, a `.git` file pointing to a missing Git directory, a moved worktree, and the exact `init` `Next:` line. The `Missing` variant and both `is_dir()` checks of the Git and common directories were removed as unreachable: Git fails first (checked by hand on Git 2.43 with a missing Git directory and with a `commondir` pointing to `/nonexistent`, both `fatal: not a git repository`). The `Unlocated` branch at round-06 `:301-303` (the worktree is not in Git's list) is reachable through a worktree moved without `git worktree repair`. It is now `Linked::Unlisted` (:303) with a message that names the main checkout and suggests `git worktree repair`, and it is tested.
- D3: `tests/cli.rs:447-451` checks the `Registry:` line in `start --hook-json` `additionalContext`. `README.md:475-477` now says the hook runs Git in a linked worktree and appends the `Registry:` line.
- D4: Backups were saved to `/config/workspace/Billet/tmp/b23-r07-backup/` (full main-checkout diff, the old `b23` worktree's uncommitted diff, its HEAD `a1485d4`). `b23-worktree-registry` was reset to `main`, and B23's hunks from the main checkout were applied there (`src/store.rs`, `src/commands.rs`, `SPEC.md`, the B23 hunks of `tests/cli.rs`). README's linked-worktree section was rewritten as `## Linked worktrees` (`README.md:113`) in `main`'s structure. In the main checkout, the same hunks were reverse-applied and the `### Linked worktrees` section was removed. B26/B29 work stays there (README restructuring, `crew/README.md`, `### Command reference` test hunk, `.blt` files).
- D5: `git_discovery` messages no longer say "linked worktree". `Linked::GitFailure { dot_git, detail }` (:334) produces `Git cannot resolve <.git file>: <Git's error>`. `init` has its own arm: `refusing to initialize a registry: Git cannot resolve …` with `Next: run \`blt init\` again once Git can resolve <.git file>`.
- SPEC.md and README.md describe the Git-directory test, plain discovery for `--separate-git-dir` and submodule checkouts, the refusal list, and the updated test plan.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `tests/cli.rs:677` `separate_git_dir_and_submodule_keep_plain_discovery`: `--separate-git-dir` checkout `init` exact output :692, `ready` lists the added issue :694, own `.blt` :695; submodule `init` :719, `ready` :721, own `.blt` :722, no `.blt` in the superproject :723; linked worktree of the separate checkout is refused naming `x.gitdir` :736-740 (disputed part). Mutant: removing the `git_dir == common` check fails this test (`init` refused with "cannot be located"). |
| D2 bare | `tests/cli.rs:582` `linked_worktree_of_bare_repository_is_refused`: `git clone --bare` layout :603-605, `repo/.git` with `core.bare=true` :614-616; `ready` and `init` both refuse, name the bare repository, and the branch copy is byte-for-byte unchanged (`refused_without_change`). Mutant `if bare { return Ok(None) }`: killed. |
| D2 missing Git / broken `.git` | `tests/cli.rs:621` `unresolvable_git_is_refused`: with `PATH` pointing to a missing directory, `ready` and `init` refuse with `Git cannot resolve <wt>/.git` and `cannot run \`git ` :642-648, tree unchanged; `.git` file `gitdir: <missing>` under an outer registry: `ready` and `init` refuse, name the `.git` file and `not a git repository: <missing>`, tree unchanged :664-667; from a subdirectory too :671. Mutant "rev-parse failure returns `Ok(None)`": killed. |
| D2 `init` Next | `tests/cli.rs:534` asserts the error ends with exactly `\nNext: cd MAIN && blt init\n` with the canonical main path. Mutant naming `cwd` instead of the main checkout: killed. |
| D2 `Unlocated`/`Unlisted` | `tests/cli.rs:539-551` moves the worktree and asserts `the main checkout MAIN does not list` and `git worktree repair`, `init` refuses, tree unchanged. Mutant removing the `Unlisted` branch (round-06 `Unlocated` at :301-303): killed. `!git_dir.is_dir()` and `!common.is_dir()` branches removed as unreachable (see Changes). |
| D3 | `tests/cli.rs:451` `context.ends_with("\n\n{registry}")`. Mutant dropping the `Registry:` line from the hook branch of `cmd_start`: killed (panic at :451). `grep -n 'runs no other' README.md` gives :476, now "In a plain checkout it runs no other executables; in a linked worktree it runs Git…". |
| D4 | `git -C /config/workspace/Billet-b23 diff main --stat`: `README.md`, `SPEC.md`, `src/commands.rs`, `src/store.rs`, `tests/cli.rs` only. `git -C /config/workspace/Billet diff --stat`: no `src/` change; `tests/cli.rs` 1 line (`### Command reference`); README without a linked-worktree section. Gates were run in `/config/workspace/Billet-b23` (see Checks run). |
| D5 | `tests/cli.rs:664-667`: `ready` and `init` errors contain the `.git` path and Git's error and `!error.contains("linked worktree")`. |

Mutants were run against `cargo test --test cli -- linked_worktree unresolvable separate_git plain_checkout`, one at a time, and the original files were restored after each (confirmed with `cmp`).

## Checks run

All in `/config/workspace/Billet-b23`:

- `cargo fmt --check`: passed.
- `cargo clippy --all-targets -- -D warnings`: exit 0, no output.
- `cargo test --all --no-fail-fast`: exit 0; `tests/cli.rs` 53 passed, another target 11 passed, two empty targets 0; 64 tests, 0 failed.

## Disputed

- D1, "A linked worktree of a separate-git-dir main checkout must use that main checkout's registry, not be refused": Git does not record where that main checkout is. Checked on Git 2.43: after `git init --separate-git-dir x.gitdir sep` and `git worktree add ../sepwt`, `git worktree list --porcelain` lists `x.gitdir` as the main worktree, both from `sep` and from `sepwt`. `x.gitdir/config` has no `core.worktree`. `x.gitdir` holds no path back to `sep`. `git -C x.gitdir rev-parse --show-toplevel` fails with "must be run in a work tree". The contract requires detection through Git, not parsing Git's files or guessing, so blt cannot find `sep` from `sepwt`. Such a worktree is refused before the branch's copy is touched. The message names the Git directory Git lists (`tests/cli.rs:736-740`). A person should decide whether that refusal is acceptable or whether another source of the main checkout path (for example a `BLT_DIR` override, already noted as separate work) is wanted.

## Unrelated problems recorded

None.

Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff 4fe46d015cda untracked e69de29bb2d1 (worktree /config/workspace/Billet-b23, branch b23-worktree-registry)
