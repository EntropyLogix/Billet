# Decision: B23, round 08

## Verdict

changes needed

## Changes

### D1 (P2) Follow the worktree's layout, not the main checkout's, when a nested repository exists only in the main checkout

- Change: `discover_linked` maps the current directory into the main
  checkout and walks there, stopping at any directory that has a `.git`
  and taking any `.blt` it meets first. When that path is a plain
  directory in the linked worktree but a separate Git repository in the
  main checkout (an initialized submodule; `git worktree add` never
  initializes submodules, so the worktree has an empty directory there),
  the result is wrong:
  - the nested repository has no `.blt`: the command is refused with "no
    .blt registry in the main checkout MAIN" although `MAIN/.blt` exists;
  - the nested repository has its own `.blt`: the command silently uses
    that repository's registry, and `check` labels it "the main
    checkout's".

  Required behaviour: from a directory that is not a separate repository
  in the worktree, a command uses the main checkout's registry that the
  same walk would reach in a plain checkout of the branch with that
  submodule uninitialized, i.e. a repository that exists only in the main
  checkout is neither a registry nor a stop for the walk. In the layout
  below, that is `MAIN/.blt` in both cases. A refusal naming the main
  checkout is printed only when the main checkout really has no registry
  on that path. Everything already protected must keep working: a nested
  registry at the same relative path
  (`linked_worktree_finds_a_nested_registry_at_the_same_path`), the
  refusal when the main checkout has no registry and a registry lies
  above it (`linked_worktree_never_uses_registry_above_main_checkout`),
  Git boundaries in plain checkouts (`git_boundary_stops_discovery`), and
  plain discovery inside a submodule checkout
  (`separate_git_dir_and_submodule_keep_plain_discovery`).
- Where: `src/store.rs` `discover_linked` (lines 349-364); a new CLI test
  in `tests/cli.rs` next to the other `linked_worktree*` tests. Update
  `SPEC.md`/`README.md` only if their description of discovery from a
  linked worktree no longer matches.
- Done when:
  - A test builds: a repository `lib` with one commit; a main checkout
    `main` with `blt init --no-hooks`, `git submodule add` of `lib` at
    `lib` (or `git init` of a nested repository over a tracked directory),
    committed; a linked worktree `wt` whose `wt/lib` is a plain (empty or
    tracked) directory. (a) Without `main/lib/.blt`: `ready`/`list` run in
    `wt/lib` succeeds and shows the main registry's issue, and `check`
    names `main/.blt`. (b) After `blt init` and an issue in `main/lib`:
    the same commands in `wt/lib` still use `main/.blt` and never show
    the nested repository's issue; nothing under `main/lib/.blt` or `wt`
    changes (`tree_bytes_b23`).
  - The current code fails the test (case a), and the mutant that reduces
    the loop guard to `if dir == main { break; }` fails it too (case b).
    The handoff names both and their results.
  - All existing tests pass; the gates (`cargo fmt --check`,
    `cargo clippy --all-targets -- -D warnings`, `cargo test --all`) pass
    in `/config/workspace/Billet-b23`, with test counts that match the run.

## Rejected points

| Point | Reason |
| --- | --- |
| M24 (loop guard reduced to `dir.join(".git").exists()`) survives | Equivalent mutant: a main checkout always has `.git` (directory or file) and bare repositories are refused earlier. No test requested. |
| Round-06 D1, separate-git-dir linked worktrees | The person accepted the refusal in round 07. Do not change it. |
| M23 (canonicalization of Git's paths) | Still no case where it changes the result. No change requested. |
| Git 2.7 as the stated minimum | Not verifiable here (only Git 2.43); rejected in rounds 06 and 07. No change requested. |

## Decided by the person

- Round 07: linked worktrees of a `git init --separate-git-dir` checkout
  are refused with a message naming the listed Git directory (answer:
  "Odmowa OK"). Still in force.

## Sources

- `.blt/docs/38d843/review/round-08/audit-lead.md`
- `.blt/docs/38d843/review/round-08/handoff.md`
- `.blt/docs/38d843/review/round-07/decision.md`
- `blt show B23`
- `AGENTS.md`
