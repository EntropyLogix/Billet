# Audit: B23, round 06 (lead)

## Verdict

changes needed — one P1 regression (checkouts whose `.git` is a file but
which are not linked worktrees are refused, `init` included), round-05 D3
only partly done (five refusal/visibility mutants survive), and the work is
not on its own branch.

## Code state

Matches the handoff (crew: HEAD 85142e906ba4cd909415366ed471200d9c647187
diff 1420436c0c42 untracked e69de29bb2d1). The fingerprinted tree is the
main checkout on `main`; besides B23 it carries uncommitted changes of other
issues (B26, B29: `README.md` restructuring, `crew/README.md`, registry
files). See lead-4.

## Findings

### lead-1 (P1) A non-linked checkout with a `.git` file is refused, `init` included

- Where: `src/store.rs:244-314` (`linked_worktree`, the `main == &show_top`
  test at :304 and the `main.join(".git").is_dir()` test at :307)
- Problem: Any checkout whose `.git` is a file is treated as a linked
  worktree, and "is it the main worktree" is decided by comparing
  `--show-toplevel` with the first entry of `git worktree list --porcelain`.
  For a checkout created with `git init --separate-git-dir` and for a
  submodule checkout, Git lists the Git directory (`sep.gitdir`,
  `.git/modules/lib`) as that entry, so the comparison fails and the checkout
  is refused as `Unlocated`. Before B23 both worked (plain upward walk;
  `cmd_init` had no worktree check). This breaks "A plain checkout and a
  repository without worktrees behave exactly as before". Linked worktrees of
  a separate-git-dir checkout are refused the same way although the main
  checkout is fine.
- Reproduce (run in a temp dir with the current `target/debug/blt`):
  `git init -q --separate-git-dir ../sep.gitdir sep && cd sep && blt init --no-hooks`
  → exit 1, `refusing to initialize a registry in a linked worktree: the main
  checkout of this linked worktree cannot be located from its Git metadata
  …/sep.gitdir`. Same in a submodule: `git submodule add ../subsrc lib && cd
  lib && blt init --no-hooks` → same refusal naming `…/.git/modules/lib`.
  `git worktree list --porcelain` in `sep` prints `worktree …/sep.gitdir`
  first while `git rev-parse --show-toplevel` prints `…/sep`.
- Expected: A checkout that is not a linked worktree (Git directory equals
  common directory) keeps the plain discovery and `init` works, for
  separate-git-dir and submodule checkouts alike. A linked worktree of a
  separate-git-dir main checkout uses that main checkout's registry. Tests
  cover both a separate-git-dir checkout and a submodule checkout.

### lead-2 (P2) Refusal coverage from round-05 D3 is incomplete

- Where: `tests/cli.rs:493-531` (`linked_worktree_refusals_do_not_use_branch_registry`),
  `tests/cli.rs:527`, `tests/cli.rs:331` (`git_boundary_stops_discovery`)
- Problem: The only blt refusal tests are "main checkout without a registry"
  and `init` in a usable worktree. The contract ("Tests cover … every refusal
  including `init`") and round-05 D3 (bare in both layouts, missing and
  unlocatable Git metadata, failing Git, refusal messages and `Next:` lines)
  are not met. The bare checks in `crew_linked_worktree` test crew's own
  refusal, not blt's. `git_boundary_stops_discovery` was changed from a
  `.git` file to a `.git` directory, so the broken-`.git`-file case lost its
  only test. Surviving mutants (full suite green):
  - M2: bare worktree treated as plain (`if *bare { return Ok(None) }`,
    `src/store.rs:298`) — branch copy used.
  - M3: `git rev-parse --show-toplevel` failure returns `Ok(None)`
    (`src/store.rs:259`) — fallback to the branch copy on a missing Git or a
    broken `.git` file.
  - M5: `init`'s `Next:` line names the current directory instead of the main
    checkout (`src/store.rs:368ff`) — the test asserts only `Next: cd `.
  - M12: the `Unlocated` branch for a toplevel absent from the worktree list
    removed (`src/store.rs:301-303`).
- Reproduce: apply each mutant in a copy and run `cargo test --all`; all
  pass.
- Expected: blt tests (not only crew tests) that kill M2, M3, M5 and M12 or
  equivalents: bare refusal in both layouts (`git init --bare` and
  `repo/.git` with `core.bare=true`) for a command and for `init`, a missing
  Git executable and a broken `.git` file for a command and for `init`, the
  exact `Next: cd MAIN && blt init` line, and an unchanged branch copy in each
  case. If the `Unlocated` branch at :301 cannot be reached, remove it
  instead of testing it.

### lead-3 (P2) `start --hook-json` redirection is untested, and README contradicts it

- Where: `src/commands.rs:1718-1726`; `README.md:470-472`
- Problem: The SessionStart hook form of `blt start` appends the
  `Registry:` line in a linked worktree, but no test asserts it (mutant M11,
  dropping that line, survives). README still says the hook "runs no other
  executables", which is false in a linked worktree, where discovery runs
  Git.
- Reproduce: mutant M11 (`redirection(cwd, &billet).filter(|_| false)` at
  :1724) passes the full suite; `sed -n 470,472p README.md`.
- Expected: a test that kills M11 (hook JSON `additionalContext` from a
  linked worktree ends with the `Registry:` line), and README states that in a
  linked worktree the hook runs Git for discovery.

### lead-4 (P2) B23 is not on its own branch and is entangled with B26/B29

- Where: main checkout `/config/workspace/Billet` on `main`; `tests/cli.rs:5987`
- Problem: AGENTS.md requires each issue on its own branch in `../Billet-bN`,
  integrated by `git rebase main` and `git merge --ff-only`. The B23 changes
  are uncommitted in the main checkout, mixed with uncommitted B26/B29 work;
  branch `b23-worktree-registry` (`../Billet-b23`, `a1485d4` plus older
  uncommitted changes) does not hold this round's code. The hunk
  `## Command reference` → `### Command reference` in `tests/cli.rs` exists
  only because of B29's README restructuring, so the B23 diff cannot be
  integrated on its own. The person decided this must be fixed (see
  decision).
- Reproduce: `git worktree list`; `git diff --stat` in the main checkout;
  `git -C ../Billet-b23 log --oneline -1`.
- Expected: only B23's changes on `b23-worktree-registry`, based on current
  `main`, with the gates passing there.

### lead-5 (P3) A stray `.git` file outside any worktree is called a linked worktree

- Where: `src/store.rs:335-340` (`unusable_worktree`, `GitFailure`)
- Problem: A directory with `.git` containing `gitdir: /elsewhere` is
  refused with "Git discovery failed for linked worktree …", and `init`
  with "refusing to initialize a registry in a linked worktree". Nothing
  shows it is a linked worktree; the refusal itself is correct.
- Reproduce: `mkdir bog && echo "gitdir: /elsewhere" > bog/.git && cd bog && blt ready`.
- Expected: the message names the `.git` file and the Git failure without
  claiming a linked worktree.

### lead-6 (P3) Handoff test count is wrong

- Where: handoff, Evidence D3
- Problem: The handoff says "51 tests passed"; `cargo test --all
  --no-fail-fast` here reports 11 unit + 50 CLI = 61 passed.
- Reproduce: run the command.
- Expected: evidence matching the actual run.

## Verified claims

- Gates (run by me in the main checkout): `cargo fmt --check` exit 0;
  `cargo clippy --all-targets -- -D warnings` exit 0;
  `cargo test --all --no-fail-fast` exit 0 (11 + 50 passed).
- Round-05 D1: done apart from lead-1. Probes: nested linked worktree uses
  `main/tools/app/.blt`; `init` there refuses with
  `Next: cd MAIN && blt init` and changes nothing; bare worktree (`--bare`
  and `repo/.git` + `core.bare=true`) refuses `ready` and `init`, naming the
  bare repository; missing Git (`PATH=/nonexistent`), broken `.git` file and
  a removed `.git/worktrees/NAME` refuse; `check --json` from a worktree is
  `[]` without a registry line (JSON unchanged by design).
- Round-05 D2: done. README "Linked worktrees" and SPEC describe discovery,
  refusals, `init`, plain checkouts, Git 2.7 and the blt-crew rooted
  commands (read).
- Round-05 D3: partly done; see lead-2 and lead-3.
- Mutants killed (copy of the tree, full suite): M1 relative path dropped
  (`linked_worktree_cli_and_mcp_use_main_registry`); M4 `init` refusal
  removed (`linked_worktree_refusals_do_not_use_branch_registry`); M6
  `Registry:` line removed (cli_and_mcp test); M7 `GIT_*` kept
  (cli_and_mcp test); M8 plain `.git` directory runs Git
  (`git_boundary_stops_discovery`, `plain_checkout_does_not_run_git_for_discovery`);
  M10 missing main registry falls back to the branch copy (refusals test);
  M13 `show` document root dropped (cli_and_mcp test).
- Mutants survived: M2, M3, M5, M12 (lead-2), M11 (lead-3), M9 (below).

## Not verified

- M9 (`!git_dir.is_dir()` → `Ok(None)`, `src/store.rs:269`) survives, but
  in my probe a removed worktree admin directory already fails in
  `git rev-parse` before that check, so the branch may be unreachable.
  Confirm by finding a state where `rev-parse --git-dir` succeeds with a
  non-directory result; otherwise it is dead code.
- That Git 2.7 is the true minimum for the plumbing used
  (`git worktree list --porcelain`, `rev-parse --git-common-dir`); only Git
  2.43 was available. Confirm by running the tests against Git 2.7.
