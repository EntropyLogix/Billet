# Audit: B23, round 07 (lead)

## Verdict

changes needed: one P2 test gap (lead-1); one disputed contract point
(separate-git-dir linked worktrees) for the person. All five round-06
decision items are done, the gates pass, and 22 of 23 mutants are killed.

## Code state

crew printed `WARNING: CHANGED since the handoff` (handoff `diff
4fe46d015cda`, now `diff 0e0424d46c11`). The handoff's fingerprint is of
the worktree `/config/workspace/Billet-b23`; crew computed "now" in its
`Root:`, the main checkout `/config/workspace/Billet` (`code_state` runs
`cd "$ROOT" && fingerprint`, `crew` :223). `blt-crew fingerprint` run in
`/config/workspace/Billet-b23` prints `HEAD 85142e9… diff 4fe46d015cda
untracked e69de29bb2d1`, the handoff's value, so the audited code is the
handed-over code. The B23 source files there were last modified at
09:33 CET, before the handoff (09:37 CET). The main checkout did change
after the handoff: at 09:45:59 CET its `README.md`, `crew/README.md` and
`tests/cli.rs` were restored to `main` (that work is now in
`/config/workspace/Billet-b29` and `-b26`); this is not B23's change.

## Findings

### lead-1 (P2) No test protects the "main checkout without a registry" refusal against a registry above the main checkout

- Where: `src/store.rs` `discover_linked` (the `if dir == main ||
  dir.join(".git").exists() { break; }` loop guard); `tests/cli.rs`
  `linked_worktree_refusals_do_not_use_branch_registry`
- Problem: The contract requires that a main checkout without a registry
  at that path is refused. If the loop guard is dropped, discovery from a
  linked worktree walks past the main checkout and uses any `.blt` in a
  directory above it. The suite does not notice: the refusal test has no
  registry above the main checkout.
- Reproduce: In a copy of the worktree, delete the guard so the `for` loop
  in `discover_linked` has no `break`; run `cargo test --test cli --
  linked_worktree unresolvable separate_git plain_checkout crew_linked
  git_boundary`: all pass (mutant M21 survived). With the current code, a
  probe with `outer/.blt`, main checkout `outer/my main` (no `.blt`) and a
  linked worktree of it: `blt ready` refuses with `no .blt registry in the
  main checkout …/outer/my main`, so the code is right and only the test is
  missing.
- Expected: A test with a registry in a directory above a main checkout
  that has none: `ready` (or another command) from the linked worktree is
  refused naming the main checkout, the outer registry is unchanged, and
  mutant M21 fails the suite.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b23`: `cargo fmt --check`
exit 0; `cargo clippy --all-targets -- -D warnings` exit 0;
`cargo test --all --no-fail-fast` exit 0 with 11 (lib), 0, 53
(`tests/cli.rs`), 0 tests passed — matches the handoff (64).

Round-06 decision:

- D1: done. `linked_worktree` returns `None` when `git_dir == common`
  (`src/store.rs`); `separate_git_dir_and_submodule_keep_plain_discovery`
  checks `init`, `add`, `ready` and the own `.blt` in both a
  `--separate-git-dir` checkout and a submodule. Mutant M9 (check removed)
  killed. The part "a linked worktree of a separate-git-dir checkout uses
  the main checkout's registry" is not done and is disputed; see below.
- D2: done. Tests exist for both bare layouts, missing Git, `.git` pointing
  to a missing Git directory (also from a subdirectory), the exact `init`
  `Next:` line, and the moved worktree (`Unlisted`). Mutants M4, M10, M7,
  M11 killed. The `is_dir()` branches are removed, as the decision allowed.
- D3: done. Mutant M17 (hook `Registry:` line dropped) killed;
  `README.md:475-477` says the hook runs Git in a linked worktree.
- D4: done. `git -C /config/workspace/Billet-b23 diff main --stat` lists
  only `README.md`, `SPEC.md`, `src/commands.rs`, `src/store.rs`,
  `tests/cli.rs`; the README/SPEC hunks are about linked worktrees only;
  the main checkout has no `src/` or `tests/` change; branch
  `b23-worktree-registry` is at `main` (85142e9).
- D5: done. `unresolvable_git_is_refused` asserts the `.git` path, Git's
  error, and `!error.contains("linked worktree")` for `ready` and `init`;
  mutant M19 (`init` accepts on `GitFailure`) killed.

Mutants, each in a copy of the worktree outside the repository, run
against `cargo test --test cli -- linked_worktree unresolvable separate_git
plain_checkout crew_linked git_boundary`, file restored and checked with
`cmp` after each:

| Mutant | Contract point | Result |
| --- | --- | --- |
| M1 linked detection removed from `discover_raw` | worktree uses main registry | killed (6 tests) |
| M2 subdirectory offset dropped (`relative = ""`) | same relative path, subdirectory | killed |
| M3 `redirection` always `None` | read commands show redirection | killed |
| M4 bare → `Ok(None)` | bare refused | killed |
| M5 missing main registry → branch's `.blt` | refusal, branch copy never used | killed |
| M6 `refuse_init_in_worktree` call removed | `init` refuses | killed (3 tests) |
| M7 `init` `Next:` names the worktree | `Next:` names main checkout | killed |
| M8 `.git` directory check removed | plain checkout runs no Git | killed |
| M9 `git_dir == common` check removed | separate-git-dir/submodule plain | killed |
| M10 rev-parse failure → `Ok(None)` | missing Git / broken `.git` refused | killed |
| M11 `Unlisted` check disabled | moved worktree refused | killed |
| M12 inherited `GIT_*` kept | discovery ignores inherited env | killed |
| M13 `Unlocated` check disabled | unlocatable main refused | killed |
| M14 text `start` without `Registry:` | `start` shows redirection | killed |
| M15 `check` without header | `check` names registry | killed |
| M16 `show` documents without main prefix | `show` document paths | killed |
| M17 hook without `Registry:` | `start --hook-json` | killed |
| M18 `init` generic refusal arm → `Ok` | `init` refuses (moved) | killed |
| M19 `init` `GitFailure` arm → `Ok` | `init` refuses (broken `.git`) | killed |
| M20 `init` bare arm → `Ok` | `init` refuses (bare) | killed |
| M21 `discover_linked` loop guard removed | main without registry refused | **survived** → lead-1 |
| M22 porcelain `bare` line ignored | bare refused | killed |
| M23 canonicalization in `git_path` removed | (defensive) | survived; see Not verified |

Probes (temporary directories, deleted):

- Disputed D1 part, Git 2.43: after `git init --separate-git-dir
  x.gitdir sep` and `git worktree add ../sepwt`, `git worktree list
  --porcelain` from `sepwt` lists `x.gitdir` as the first worktree;
  `x.gitdir` config has no `worktree` key; no file in `x.gitdir` contains
  the `sep` path; `git -C x.gitdir rev-parse --show-toplevel` fails with
  `fatal: this operation must be run in a work tree`. `blt ready` in
  `sepwt` refuses with `the main checkout of this linked worktree cannot be
  located: Git lists …/x.gitdir …` and never uses the branch's copy. The
  developer's claim holds: Git's plumbing does not name `sep`.
- Main checkout path with a space: `init` in the linked worktree prints
  `Next: cd '…/outer/my main' && blt init`, quoted correctly.
- Main checkout reached through a symlinked parent: Git prints real paths
  for `--show-toplevel`, `--git-dir`, `--git-common-dir` and
  `worktree list`; `blt check` from the worktree names the main registry.
- No comments added in `src/` or `tests/` (`git diff main -- src tests`,
  grep for `//`).

## Not verified

- Git 2.7 as the minimum version (`README.md:122`, `SPEC.md:23`): only
  Git 2.43 is installed. Confirming needs a run of the linked-worktree
  tests with Git 2.7.
- M23 (no canonicalization of Git's paths) survived, but I found no case
  where it changes the result: Git printed real paths in the symlink probe.
  A case where Git prints a non-canonical path for the main worktree or
  common directory would show whether the step matters and needs a test.
