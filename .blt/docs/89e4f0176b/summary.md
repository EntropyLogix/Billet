# Archive: B236

## Work

Fixed three run-isolation faults in cruise start, answer, and end handling using existing locks and run IDs:
1. An answer starts only the driver of the run whose issue it answered, and starts no driver if that run is gone.
2. Fresh starts check for a live run and write the queue under the shared end lock; a second fresh start (including one sharing a busy issue) joins the live run by the rules of an add. Drivers act only on their own run, and preparation holds the end lock through claim, worktree, and handoff writes.
3. A failed read of `events` returns an error with the path, keeps the end for the next call, and sends no signal.

Added deterministic tests for each point with no sleep ordering.

## Decisions

- Closer questions (`questions/13-closer.md`): approved resolving the rebase conflict with B233 (`5e3c1c2`) by taking `main`'s side in both hunks and changing `note_wait_until` to `&self` with `self.append_events`.
- Closer questions (`questions/13-closer.md`): approved Option A to add `#[allow(clippy::too_many_arguments)]` on `note_wait_until` to pass Clippy.
- Closer questions (`questions/13-closer.md`): after amending broke the approved rebase check, approved resetting to `53a065f` and redoing the conflict fix with the allow attribute inside the rebase.
- Closer questions (`questions/13-closer.md`): approved re-running the flaky `loop_navigator_refuses_a_busy_interrupted_place` test under `+1.89` three times and then running the full `+1.89` suite once more before finishing.

## Rejected points

- Round 03 `lead-2`: stays a proposal. The code holds the end lock through the worktree and handoff writes; extra tests for that guard were not required.

## Commits

a4c56df Keep a cruise answer, start and end in their own run
deca849 Close Keep a cruise answer, start and end in their own run

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/questions/13-closer.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-01/conflict-fix.diff'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-02/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-02/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-02/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-03/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-03/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-03/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-04/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-04/conflict-fix.diff'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-04/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/review/round-04/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/89e4f0176b/sessions.jsonl'
