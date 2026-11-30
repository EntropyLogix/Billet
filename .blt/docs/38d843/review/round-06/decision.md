# Decision: B23, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Keep non-linked checkouts with a `.git` file on plain discovery

- Change: `linked_worktree` treats every `.git` file as a possible linked
  worktree and decides "main worktree" by comparing `git rev-parse
  --show-toplevel` with the first entry of `git worktree list --porcelain`.
  For a checkout made with `git init --separate-git-dir` and for a submodule
  checkout, Git lists the Git directory there, so the checkout is refused as
  unlocatable and even `blt init` fails. Decide "linked worktree" by Git's
  own answer (the worktree's Git directory differs from the common
  directory, via `git rev-parse`), so that a checkout that is not a linked
  worktree keeps the plain upward discovery and `init` exactly as before B23.
  A linked worktree of a separate-git-dir main checkout must use that main
  checkout's registry, not be refused.
- Where: `src/store.rs` (`linked_worktree`, around :244-314, including the
  `main.join(".git").is_dir()` test at :307)
- Done when: in a `git init --separate-git-dir ../x.gitdir sep` checkout and
  in a submodule checkout, `blt init --no-hooks`, `add` and `ready` succeed
  and use the checkout's own `.blt`; from a linked worktree of the
  separate-git-dir checkout, `ready` uses the main checkout's registry. CLI
  tests cover all three and fail if the current comparison is restored.

### D2 (P2) Test every blt refusal and the exact `init` guidance

- Change: Add blt (not crew) tests for the refusals the contract and
  round-05 D3 list. Restore a test for a broken `.git` file (the case
  `git_boundary_stops_discovery` used to cover before it was switched to a
  `.git` directory).
- Where: `tests/cli.rs`
- Done when: tests exist and pass for: a linked worktree of a `git init
  --bare` repository and of a `repo/.git` repository with `core.bare=true`
  (a command and `init` both refuse, name the bare repository, branch copy
  unchanged); a missing Git executable and a `.git` file pointing to a
  missing Git directory (a command and `init` refuse, branch copy unchanged);
  `init` in a usable linked worktree printing exactly
  `Next: cd MAIN && blt init` with the main checkout's path. Each of these
  mutants must fail the suite: bare treated as plain (`if *bare { return
  Ok(None) }`); a `rev-parse --show-toplevel` failure returning `Ok(None)`;
  the `init` `Next:` line naming the current directory instead of the main
  checkout; the `Unlocated` branch at `src/store.rs:301-303` removed. If
  that `Unlocated` branch (or the `!git_dir.is_dir()` branch at :269) cannot
  be reached, remove it instead of testing it, and say so in the handoff.

### D3 (P2) Cover the hook form of `start` and correct README

- Change: Test that `blt start --hook-json` from a linked worktree carries
  the `Registry:` line in `additionalContext`. In README's agent-integration
  section, replace "runs no other executables" with a statement that is true
  in linked worktrees, where discovery runs Git.
- Where: `tests/cli.rs`; `README.md:470-472`
- Done when: removing the `Registry:` line from the hook branch of
  `cmd_start` (`src/commands.rs:1724`) fails a test, and README no longer
  claims the hook runs no other executables in a linked worktree.

### D4 (P2) Move B23 onto its own branch

- Change: Put only B23's changes on `b23-worktree-registry` in
  `../Billet-b23`, based on the current `main`, as AGENTS.md requires. Leave
  out B26/B29 work (README restructuring, `crew/README.md`, registry files)
  and any test hunk that exists only for it, such as `## Command reference`
  → `### Command reference` in `tests/cli.rs`. Restore the main checkout's
  tracked files to what they were without B23's changes, keeping other
  issues' uncommitted work there intact.
- Where: `../Billet-b23` (branch `b23-worktree-registry`); main checkout
  `src/store.rs`, `src/commands.rs`, `tests/cli.rs`, `README.md`, `SPEC.md`
- Done when: `git -C ../Billet-b23 diff main` contains only B23 changes;
  `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test --all` pass there; the handoff names that worktree and its
  fingerprint, and its evidence (test counts) matches the actual run.

### D5 (P3) Do not call a stray `.git` file a linked worktree

- Change: When Git fails for a `.git` file, the refusal names the `.git`
  file and Git's error without asserting that the directory is a linked
  worktree; `init`'s refusal likewise.
- Where: `src/store.rs` (`unusable_worktree`, `refuse_init_in_worktree`)
- Done when: `blt ready` and `blt init` in a directory whose `.git` file says
  `gitdir: /elsewhere` refuse, name that `.git` file and Git's error, and do
  not contain "linked worktree"; a D2 test asserts this.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-6 (wrong test count in handoff) | Folded into D4's handoff criterion; no code change. |
| M9 (`!git_dir.is_dir()` mutant survives) | Not reproduced as a gap: Git fails first in the probe. Handled by D2's "remove if unreachable" clause. |
| Git 2.7 as the minimum | Not verified (only Git 2.43 available); no change requested. |

## Decided by the person

- lead-4: B23 must be moved onto its own branch `b23-worktree-registry` in
  `../Billet-b23`, separated from B26/B29 (answer: "Tak, wymagaj") → D4.

## Sources

- `.blt/docs/38d843/review/round-06/audit-lead.md`
- `blt show B23`
- `.blt/docs/38d843/review/round-06/handoff.md`
- `.blt/docs/38d843/review/round-05/decision.md`
- `AGENTS.md`
