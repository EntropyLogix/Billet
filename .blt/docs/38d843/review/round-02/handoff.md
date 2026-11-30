# Handoff: B23, round 02

## Summary

All five decision items (D1–D5) are implemented in the uncommitted worktree
`../Billet-b23` (branch `b23-worktree-registry`, base `e17d887`; changed
files: README.md, SPEC.md, src/commands.rs, src/store.rs, tests/cli.rs).
`linked_worktree` now tells apart four kinds of linked worktree: one with a
main checkout, one of a bare repository (decided only by `core.bare`), one
whose main checkout cannot be located, and one whose git directory is
missing or has no readable `commondir`. Every kind except the first is
refused by every command, `init` included, with a message naming the
directory and saying that blt never uses the branch's copy of `.blt`.

## Changes

- **D1** `src/store.rs:215-226`: a `.git` file whose git directory does not
  exist gives `Linked::Missing(gitdir)`. So does a git directory under a
  `worktrees/` directory without a readable `commondir`, and a `commondir`
  that points to a missing directory. A git directory that exists, has no
  `commondir` and is not under `worktrees/` (a submodule) stays a plain
  checkout (`Ok(None)`). `unusable_worktree` (`src/store.rs:245-265`) holds
  the refusal messages. `discover_linked` and `refuse_init_in_worktree`
  (`src/store.rs:311-315`) use them, so `init` refuses too, with
  `Next: run `blt init` in the repository's main checkout`. SPEC.md:32-45
  replaces the old sentence with "A submodule's `.git` file whose git
  directory exists and has no `commondir` is a plain checkout" and lists the
  refusals.
  The existing test `git_boundary_stops_discovery` used a `.git` file
  pointing to the nonexistent `/elsewhere`. Under D1 that is now a refusal,
  so the test now points the `.git` file to an existing directory
  `modules/repo` with no `commondir` (tests/cli.rs:337-346). This is the
  submodule layout D1 keeps as a plain checkout, and the test still asserts
  that discovery stops at the boundary and that `init` succeeds
  (tests/cli.rs:353).
- **D2** `src/store.rs:228-241`: `config_is_bare(&common)` is checked first
  and alone decides `Linked::Bare`. A common dir that is not a `.git`
  directory inside a checkout now gives `Linked::Unlocated(common)`, with the
  message "the main checkout of this linked worktree cannot be located from
  its git directory GD". `init` gets the generic `Next:` (main checkout), not
  "non-bare clone". SPEC.md:34-39 and README.md:102-106 name the case.
- **D3** tests/cli.rs:461-474: a document `plan.md` in the main checkout's
  `.blt/docs/KEY/`. `show` from the worktree subdirectory must list it as
  `MAIN/.blt/docs/KEY/plan.md`, and `show --json` as a relative path.
- **D4** new test
  `linked_worktree_of_a_bare_repository_in_a_dot_git_directory_is_refused`
  (tests/cli.rs:608-629): `git clone --bare main repo/.git`, worktree
  `rwt`. `ready` and `init --no-hooks` refuse with "bare repository
  …/repo/.git", `init` does not print `Next: cd `, the worktree is unchanged
  and no `repo/.blt` appears.
- **D5** SPEC.md:26-33: the `Registry:` line is now attributed to the text
  output of `show` and `check`, the text of `start` and its `--hook-json`
  context. `show --json` and `start --json` "instead add a `registry`
  field".

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `linked_worktree_with_a_missing_git_directory_is_refused` (tests/cli.rs:670): for main renamed to `main2`, `commondir` removed, and `.git/worktrees/wt` removed, `ready`, `add x --approved`, `init`, `init --no-hooks` in `wt` and `wt/sub` fail with "the git directory MAIN/.git/worktrees/wt " and "never uses the branch's copy" (assertion tests/cli.rs:688-689). `wt` with its copy is byte-identical (snapshot, tests/cli.rs:694), the moved registry is unchanged (tests/cli.rs:702). Submodule-style plain checkout: `git_boundary_stops_discovery` passes (tests/cli.rs:353). Audit probe, run by me with `target/debug/blt` in a scratch repo after `mv main main2`: `blt add x --approved` in `wt` → exit 1, `blt: the git directory …/main/.git/worktrees/wt of this linked worktree is missing or has no readable commondir (was the main checkout moved or the worktree pruned?); blt never uses the branch's copy of .blt`. File hashes of `wt` were the same before and after, and `main2/.blt/open` stayed empty. Mutants (each run by me, then reverted): `Missing(gitdir)` → `Ok(None)` at src/store.rs:216 and `under_worktrees…` → `Ok(None)` at src/store.rs:223 both fail this test. |
| D2 | `linked_worktree_without_a_locatable_main_checkout_is_refused` (tests/cli.rs:632): `git init --separate-git-dir ../gd` + `git worktree add ../wt`. `ready` and `add` refuse with "cannot be located from its git directory GD" and without "bare repository" (tests/cli.rs:652-655). `init --no-hooks` refuses without "bare repository"/"non-bare" and with `Next:` (tests/cli.rs:660). The worktree is unchanged, and the main checkout (`.git` file, no `commondir`) still works as a plain checkout. Mutant `Unlocated` → `Bare` at src/store.rs:241 fails it at tests/cli.rs:651. |
| D3 | Assertion tests/cli.rs:465-470 in `linked_worktree_uses_the_main_checkouts_registry`. The mutant "delete `output.push_str(&root);` at src/commands.rs:1988" (listed documents without the root prefix) fails the test at tests/cli.rs:465 (run by me, then reverted). |
| D4 | Assertions tests/cli.rs:623-626. The mutant "`config_is_bare` returns `false`" (src/store.rs:172) fails this test (tests/cli.rs:623) and `linked_worktree_of_a_bare_repository_is_refused` (tests/cli.rs:593) (run by me, then reverted). |
| D5 | SPEC.md:26-33. In a scratch repo, `blt start --json` run in a linked worktree printed an object with the keys `['registry', 'workflow']` and `registry` = `…/main/.blt`. `blt start --json \| grep -c "Registry:"` → `0`. |

## Checks run

Run in `/config/workspace/Billet-b23` after the last edit:

- `cargo fmt --all -- --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0, no warnings
- `cargo test --locked` → exit 0 (lib 11 passed, cli 53 passed, 0 failed)
- `cargo +1.89 test --locked` → exit 0 (lib 11 passed, cli 53 passed, 0 failed)

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD e17d887043eba2bdb196cc7477d652f197679d90 diff e69de29bb2d1 untracked e69de29bb2d1
