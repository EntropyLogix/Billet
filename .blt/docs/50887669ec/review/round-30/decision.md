# Decision: B129, round 30

## Verdict

changes needed

## Changes

Stage 8 gets one more fix round (Q3) with D1. D1-D4 of round 29 are done;
only the CI proof of its D1 is open. Do not start stage 9.

### D1 (P3) Show Git's error lines of the registry lookup (lead-1)

- Change: the Git calls that find the registry and the branch of the
  worktree show the same stderr as 1.5.0: `locate` (1.5.0 lines 303-308:
  `symbolic-ref`, `--git-dir`, `--git-common-dir`, `worktree list`) and
  the closer (1.5.0 line 3072, `symbolic-ref`). Calls that 1.5.0 runs with
  `2>/dev/null` stay silent. Exit codes, stdout and refusals do not
  change.
- Where: `src/loop/issue.rs` (`locate`, `worktree_main`),
  `src/loop/close.rs:463`.
- Done when: a test with an empty ref file of the current branch compares
  exit code, stdout and stderr of the shell and the hand-off for `status`,
  `archive`, `close` (one and two IDs), `audit` (closed and review) and
  `dev`; and one for `close B1` with an empty ref file of the worktree
  branch. A direct run of the binary shows the same lines. With a
  detached HEAD and with no commit, stderr stays as in 1.5.0. If the
  hand-off prints a line two times only because the script and the binary
  each find the registry, the handoff names the case, and the test of that
  case runs the binary. A mutant that hides the line fails a test.

The README gates, `cargo +1.89 test --locked` and Windows Clippy pass. No
push, no CI run and no install from the branch.

## Rejected points

| Point | Reason |
| --- | --- |
| One more `fatal: not a git repository` line in `close` when `git rev-parse --git-common-dir` fails | Only a stub makes it; the line names a random temporary folder. D4 of round 29 fixed the result for this case, and the port gives it. |
| Windows cause of the red close goldens is not named | Round 29 D1 allows "the next CI log must show it"; no push tonight (person, note of 2026-12-12 00:33:55). A red OS there is a change of the next lead decision. |

## Decided by the person

None in this round. No contract point changed.

## Sources

- `blt show B129`; `architecture.md` (G2-G5, E1-E6, stage 8);
  `review/round-29/decision.md`; `review/round-30/handoff.md`;
  `review/round-30/audit-lead.md`, the only report of this round.
