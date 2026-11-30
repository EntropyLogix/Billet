# Handoff: B23, round 01

## Summary

In a linked git worktree every `blt` command except `init` (CLI and MCP) now
uses the main checkout's registry, found from the same path relative to the
repository root; the branch's copy of `.blt` is never read or written.
`show`, `check` and `start` name the registry. A bare repository's worktree,
a main checkout without a registry, and `blt init` in a linked worktree are
refused. Code is on branch `b23-worktree-registry` in the worktree
`../Billet-b23` (uncommitted). The person decided in this session to proceed
without the designer and the architect.

## Changes

- `src/store.rs:192` `linked_worktree`: finds the nearest ancestor with a
  `.git`; a `.git` file whose `gitdir` has a `commondir` is a linked worktree
  (paths resolved lexically, git is not run). The main checkout is the parent
  of the common dir when it is named `.git`, is a directory, and `core.bare`
  is not true; otherwise it is reported as a bare repository. A `.git`
  directory, a submodule's `.git` file or an unreadable pointer stays a plain
  checkout.
- `src/store.rs:225` `discover_linked`, called first in `discover_raw`: walks
  up from `main/<cwd relative to the worktree root>` to the main checkout's
  root for the nearest `.blt`; refuses a bare repository (naming its git
  directory) and a main checkout without a registry (naming the main
  checkout). Plain checkouts take the unchanged old loop.
- `src/store.rs:256` `refuse_init_in_worktree`, called in `cmd_init`
  (`src/commands.rs:1383`) before `store::init` and the integration install:
  refuses with `Next: cd MAIN && blt init` (main path shell-quoted when
  needed); for a bare repository, `Next: run `blt init` in a non-bare clone
  of the repository`.
- `src/commands.rs:696` `redirection`: in a linked worktree only, the line
  `Registry: PATH (the main checkout's; this is a linked worktree)`.
  Used by `show` (text: before `Documents:`, and document paths are printed
  from the main checkout's root), `check` (text: first line), `start` (text:
  last line; `--hook-json`: appended to `additionalContext`). `show --json`
  and `start --json` get a `registry` field. `docs_dir`/`docs` stay relative
  so blt-crew from B21 (which reads `docs_dir` after `cd ROOT`) is unaffected;
  `check --json` keeps its array shape and has no registry field.
- SPEC.md: discovery bullet rewritten (the old "no redirect to another
  checkout" clause removed), new linked-worktree bullet, "Each checkout sees
  its own files" qualified, new acceptance check. README.md: new
  "Linked worktrees" subsection under Quick start; Scope notes lock bullet
  qualified.
- tests/cli.rs: helpers `git`, `repo_with_worktree`, `snapshot_tree` and five
  tests (below), using real `git worktree add` / `git clone --bare`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Linked worktree uses the main registry, all commands except `init` | `linked_worktree_uses_the_main_checkouts_registry`: `ready` from worktree root and subdirectory sees an issue added in main after branching (tests/cli.rs:422); `claim`/`note`/`add` from a subdirectory land in main (tests/cli.rs:427, 432, 435); the branch's copy is byte-identical afterwards (tests/cli.rs:439, 488) |
| Same path relative to the repository root | `linked_worktree_finds_a_nested_registry_at_the_same_path`: nested `tools/app/.blt` found from `wt/tools/app/src` (tests/cli.rs:515, 518); from the worktree root it is refused, not taken from the copy (tests/cli.rs:523) |
| MCP uses the same registry | tests/cli.rs:481 (`show` over MCP has `registry`), tests/cli.rs:486 (`note` over MCP lands in main) |
| `show` and `check` name the registry; `start` too | tests/cli.rs:445, 449 (text `Registry:` line and main-checkout document path), 454-455 (`registry` field, `docs_dir` still relative), 458 (`check` text), 461 (`start` text), 466 (`start --hook-json`), 463 (`start --json` `registry`) |
| Bare repository's worktree refused, copy unused | `linked_worktree_of_a_bare_repository_is_refused`: tests/cli.rs:575 (`ready`, `add`, `check`), 584 (worktree unchanged) |
| Main checkout without a registry refused, naming it | `linked_worktree_refuses_without_a_main_registry`: `ready`/`show`/`check`/`start`/`add` from root and subdirectory, tests/cli.rs:549-550; worktree unchanged tests/cli.rs:555 |
| `blt init` in a linked worktree refuses without changes, with `Next:` | `init_in_a_linked_worktree_refuses_without_changes`: root and subdirectory, with and without `--no-hooks`/`--prefix`, with and without a main registry, tests/cli.rs:611-612; worktree and main unchanged tests/cli.rs:617-618; bare case message and `Next:` tests/cli.rs:580-583 |
| Plain checkout and repository without worktrees unchanged | tests/cli.rs:491-496 (main checkout: no `Registry:` line, no `registry` field, `check` prints exactly `registry is clean`); existing `session_start_hook_payload_is_static_and_read_only` equality tests/cli.rs:1325; existing `git_boundary_stops_discovery` (fake `gitdir: /elsewhere` file stays a plain boundary, tests/cli.rs:331) and `init_and_nested_discovery` (tests/cli.rs:179) pass unchanged |
| SPEC.md and README.md describe discovery and the `init` refusal | `git -C ../Billet-b23 diff main -- SPEC.md README.md` (bullets under "Installation And Project Discovery" and "Acceptance Checks"; README "Linked worktrees") |
| blt-crew's `cd ROOT && blt` from B21 stays valid | Not tested against the B21 branch (it is not merged into `main`). Reasoning from code read in `../Billet-b21/crew/bin/crew:120-127`: crew `cd`s into the main checkout, where `blt` takes the plain-checkout path; `docs_dir` in `show --json` is unchanged in both modes (tests/cli.rs:455) |

## Checks run

In `../Billet-b23`, after the last edit:

- `cargo fmt --all -- --check` → exit 0
- `cargo clippy --locked --all-targets -- -D warnings` → exit 0
- `cargo test --locked --lib --test cli` → 11 + 50 passed, exit 0
- `cargo +1.89 test --locked` → 11 + 50 passed, exit 0

## Disputed

None.

## Unrelated problems recorded

None.

Fingerprint: HEAD e17d887043eba2bdb196cc7477d652f197679d90 diff b97304be4ae6 untracked e69de29bb2d1
