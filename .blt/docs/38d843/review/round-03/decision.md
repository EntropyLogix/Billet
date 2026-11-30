# Decision: B23, round 03

## Verdict

changes needed

## Changes

### D1 (P3) Remove the comments added in `tests/cli.rs`

- Change: remove every comment B23 adds to `tests/cli.rs` (the `//` lines in the new worktree tests and the `///` lines above the helper that builds `d/main` and `d/wt`); carry what they said in test and helper names. `AGENTS.md`: "No comments in code, except for an external constraint the code cannot express." Tests are code.
- Where: `tests/cli.rs`.
- Done when: `git diff main -- src tests | grep -E '^\+\s*//'` prints nothing, and the gates pass.

### D2 Rebase on the current `main` before handing over

- Change: commit the work on branch `b23-worktree-registry` (without `.blt`) and rebase it on the current `main`, which has moved past `e17d887`; `git merge-tree` shows no conflicts.
- Where: worktree `/config/workspace/Billet-b23`.
- Done when: `main` is an ancestor of `HEAD`, the gates pass on the rebased code, and the round 04 handoff has a fingerprint computed in the worktree after the rebase.

## Rejected points

| Point | Reason |
| --- | --- |
| `core.bare = "tr"ue` (partly quoted) is not read as bare | Outside round 02's D1 (inline comments and a quoted value); git accepts it, but no change is required. |

## Decided by the person

No points needed the person's decision in this round.

## Sources

- `.blt/docs/38d843/review/round-03/audit-lead.md` — lead-1 → D1; D2 because `main` moved past the branch base. D1–D3 from round 02 checked and done.
