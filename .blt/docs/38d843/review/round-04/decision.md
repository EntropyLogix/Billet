# Decision: B23, round 04

## Verdict

changes needed

## Changes

### D1 (P3) Detect linked worktrees through git, not by parsing git's files

- Change: the hand-written reading of git's files keeps diverging from git (round 02: inline comments and quotes in `core.bare`; round 04: a `[core]` header followed by a comment, e.g. `[core] # x` or `[core]; x`, makes `bare.git` get the "cannot be located" refusal and makes a bare repository in `r/.git` look like a main checkout `r`, with `init` printing `Next: cd …/r && blt init`). As decided (see the contract), replace it with git itself: keep only the cheap check whether `.git` is a directory (plain checkout, git is not run); when `.git` is a file, ask git through stable plumbing — `git rev-parse` (git dir, common dir) and `git worktree list --porcelain` (main checkout as the first entry, `bare` marker) — and drop the own parsing of the `.git` pointer, `commondir` and `config`. Run git for the directory blt stands in (`git -C`) with `GIT_DIR`, `GIT_WORK_TREE` and similar variables removed from its environment. If git is missing or fails, refuse with a message saying so; never fall back to the branch's copy. State the minimum git version in README.md.
- Where: `src/store.rs` (`linked_worktree` and the parsing helpers), `src/commands.rs` if messages change, README.md, SPEC.md, `tests/cli.rs`.
- Done when: every existing linked-worktree test passes (bare repository in `bare.git` and in `r/.git`, `--separate-git-dir`, missing git directory, missing `commondir` target, submodule-style plain checkout, nested registry, `init` refusals); new tests cover the `[core] # x` and `[core]; x` headers in both layouts (bare-repository refusal, no `Next: cd` from `init`), a failing git (for example `PATH` without git) refused without using the branch copy, and an inherited `GIT_DIR` not changing the result; a checkout whose `.git` is a directory still works with git absent from `PATH`; no code in `src/` reads `commondir` or git's `config` any more.

## Rejected points

| Point | Reason |
| --- | --- |
| Priority P2 for 2-1 | Confirmed, but P3: every variant still refuses and never uses the branch's copy of `.blt`; the defect is the wrong refusal kind and the `init` advice, the same class as round 02's D1. |

## Decided by the person

- Worktree detection relies on git (stable plumbing), not on parsing git's files (→ D1; recorded in the contract). Decided after round 05 had started: D1 replaces the earlier "recognize a commented `[core]` header" item.

## Sources

- `.blt/docs/38d843/review/round-04/audit-lead.md` — accepted, no findings.
- `.blt/docs/38d843/review/round-04/audit-2.md` — 2-1 confirmed by the lead (probe with `[core] # trailing` and `[core]; x` in `bare.git` and `r/.git`, compared with `git config`) → D1.
