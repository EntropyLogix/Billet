# Decision: B135, round 07

## Verdict

changes needed

## Changes

### D1 (P2) Remove a clean report-only worktree after a rebase

- Change: Accept `lead-1`. Commits that receive itself checked out or made in the report worktree (the fetched PR head and the commits of its rebase) do not count as local work. Keep the rest of the D2 check from round 06.
- Where: `loop/bin/loop:5632-5646` (`receive_prune_reflog_clear`), and the data it needs from the run that made the worktree (`report-owner`, `:5476`).
- Done when: A test makes main move after the PR, so receive rebases the PR, and gets `changes needed` with no `yes`. After the PR is closed, the next `receive N` removes the reports and the worktree. `loop_receive_keeps_a_worktree_whose_reflog_holds_local_commits` still passes.

### D2 (P2) Do not trust refs that die with the worktree

- Change: Accept `lead-2`. A reflog commit is safe only when it is an ancestor of the old head (or of a commit from D1) or is held by a ref that stays after `git worktree remove` (not `refs/worktree/*`, `refs/bisect/*` or other per-worktree refs).
- Where: `loop/bin/loop:5640-5643`.
- Done when: A test makes a local commit on detached HEAD in an old report worktree, points `refs/worktree/keep` at it, and checks out the old head. The next `receive N` removes the reports, keeps the worktree, and the commit is still in its reflog.

## Rejected points

| Point | Reason |
| --- | --- |
| `agy-settings.json` left in the workspace | Not verified by a run, and it is not a report or a copy of one. Not part of the contract. |
| `Finding:` in an indented code block | Not verified by a run; the role text forbids code blocks, and a bad line stops safely. |

## Decided by the person

No contract or scope point was changed or asked. No design or architecture step.

## Sources

- B135 description (Hash a9c97c4404e44398), round 07 `handoff.md`, round 06 `decision.md`.
- Round 07 `audit-lead.md`: accepted `lead-1` and `lead-2`. No other auditor report was present (`blt-loop status B135`: no report in progress).
