# Audit: B23, round 10 (lead)

## Verdict

accepted: no findings. D1 and D2 of the round-09 decision are done, each
named mutant is killed by the new test, the gates pass, and every contract
point has at least one killed mutant.

## Code state

`blt-crew audit B23` reported: `Code: matches the handoff (HEAD
85142e906ba4cd909415366ed471200d9c647187 diff d3fd3eecad35 untracked
e69de29bb2d1)`. Audited in `/config/workspace/Billet-b23` (branch
`b23-worktree-registry`); `git status --short` there lists only `README.md`,
`SPEC.md`, `src/commands.rs`, `src/store.rs`, `tests/cli.rs`, unchanged after
the audit.

## Findings

None.

## Verified claims

Gates, run by me in `/config/workspace/Billet-b23`:

- `cargo fmt --check`: exit 0.
- `cargo clippy --all-targets -- -D warnings`: exit 0, no warnings.
- `cargo test --all`: exit 0; lib 11 passed, main 0, `tests/cli.rs` 57
  passed, doc 0; matches the handoff's counts.

Round-09 decision, read in `tests/cli.rs`:

- D1: `linked_worktree_ignores_submodule_only_in_main_checkout`
  (`tests/cli.rs:622`) adds a real submodule with
  `-c protocol.file.allow=always submodule add`, asserts `main/lib/.git` is a
  file and `wt/lib` an empty directory without `.git` (`:651-654`), runs
  `blt init --no-hooks` and an issue in `main/lib`, then checks through
  `sees_only_main_registry` (`:589-603`: `ready`/`list` contain the main
  issue and not the foreign one; `check` output is exactly the
  `Registry: <main>/.blt (the main checkout's; this is a linked worktree)`
  line plus `registry is clean`) and that `main/lib/.blt` and `wt` are
  byte-identical before and after (`:661-662`). Done.
- D2: `linked_worktree_ignores_nested_repositories_only_in_main_checkout`
  (`tests/cli.rs:667`) builds `main` tracking `a/b/f`, the linked worktree,
  then `git init` + `blt init` + an issue in `main/a` and `git init` in
  `main/a/b`; asserts from `wt/a/b` via `sees_only_main_registry` and that
  `main/a/.blt` and `wt` are unchanged (`:692-693`). Done.
- "Both changes": no product code changed in this round per the handoff;
  I did not verify that against round 09 (no commit to diff), but the
  mutants below confirm `src/store.rs:360` still reads
  `.rposition(|dir| dir != &main && dir.join(".git").exists())`.

Mutants, each applied alone to a copy of the worktree in a temporary
directory outside the repository, `cargo test --all --no-fail-fast`, copy
deleted afterwards:

| Mutant | Contract point | Result |
| --- | --- | --- |
| M1 `src/store.rs:360` `.join(".git").exists()` → `.is_dir()` | D1, main-only submodule is no stop | killed by `linked_worktree_ignores_submodule_only_in_main_checkout` only |
| M2 `src/store.rs:360` `.rposition(` → `.position(` | D2, nested main-only repositories | killed by `linked_worktree_ignores_nested_repositories_only_in_main_checkout` only |
| M3 `git_dir == common` → `\|\| true` (linked treated as plain) | every command uses the main registry | killed by 9 tests incl. `linked_worktree_cli_and_mcp_use_main_registry` |
| M4 bare check disabled | bare repository refused | killed by `linked_worktree_of_bare_repository_is_refused` |
| M5 `refuse_init_in_worktree` call removed from `cmd_init` | `init` refuses | killed by `linked_worktree_refusals_do_not_use_branch_registry`, `linked_worktree_of_bare_repository_is_refused`, `unresolvable_git_is_refused` |
| M6 `relative` forced to `""` | same relative path, subdirectory | killed by `linked_worktree_cli_and_mcp_use_main_registry` |
| M7 fall back to the nearest `.blt` above cwd when main has none | no registry in main is refused, branch copy never used | killed by `linked_worktree_refusals_do_not_use_branch_registry`, `linked_worktree_never_uses_registry_above_main_checkout` |
| M8 `redirected_from` returns `None` | read commands name the registry | killed by 4 tests incl. `linked_worktree_cli_and_mcp_use_main_registry` |
| M9 `rev-parse` failure → `Ok(None)` | failing git is a refusal | killed by `unresolvable_git_is_refused` |
| M10 unlisted-worktree check disabled | moved worktree refused | killed by `linked_worktree_refusals_do_not_use_branch_registry` |
| M11 unlocated-main check disabled | separate-git-dir refusal (person's round-07 decision) | killed by `separate_git_dir_and_submodule_keep_plain_discovery` |
| M12 `metadata.is_dir()` early return disabled | `.git` directory runs no git | killed by `git_boundary_stops_discovery`, `plain_checkout_does_not_run_git_for_discovery` |
| M13 walk does not stop at the main checkout | registry above main never used | killed by `linked_worktree_never_uses_registry_above_main_checkout` |
| M14 `show` drops the main-checkout prefix of `Documents:` | `show` names the registry | killed by `linked_worktree_cli_and_mcp_use_main_registry` |
| M15 `start` drops the `Registry:` line | `start` makes the redirection visible | killed by `linked_worktree_cli_and_mcp_use_main_registry` |

Probe (built binary, temporary directory, deleted afterwards): main checkout
with the registry in a subdirectory `main/pkg/.blt`, linked worktree `wt`;
from `wt/pkg/deep`, `blt add` wrote to `main/pkg/.blt` and `git status` in
`wt` stayed clean; `show` printed `Registry: <main>/pkg/.blt (...)` and
`Documents: <main>/pkg/.blt/docs/...`; `start` and `start --json` named
`<main>/pkg/.blt`; `blt init` exited 1 with the refusal and
`Next: cd <main> && blt init`.

README.md:122 and SPEC.md:23 state "Git 2.7 or newer"; README.md:113-140
and SPEC.md:23-45 describe discovery from linked worktrees and the `init`
refusal (unchanged since round 09).

Subtasks: `blt tree B23` lists none.

## Not verified

- Git 2.7 as the minimum: only Git 2.43 is available here; rejected as a
  point in rounds 06–09.
- That the existing `linked_worktree_ignores_repository_only_in_main_checkout`
  keeps the same assertions as in round 09: round 09 has no commit to diff
  against. Its current assertions (before and after `blt init` in
  `main/lib`, via `sees_only_main_registry`, and the byte comparisons) cover
  the round-08 decision; M1-M2 and the full suite pass on the clean code.
