# B226: round 06 (navigator, 2026-12-20)

## Developer

Fix only D1 to D3 of `review/round-05/decision.md`. Each has a small fix.
Check this approach on the code first; if it is wrong, say why in the handoff.

1. D1, new start over an ended run (`src/loop/cruise.rs`): do all in one hold
   of the end lock, in this order: the checks, read the old end, print it, then
   publish the new run, then clean up. If the print fails, stop: nothing has
   changed and the next reader still gets the old end. If the publish fails,
   the old end stays and can print again. Signal after the publish. Release the
   end lock only after the cleanup of the `.loop-old` files. Take no lock in
   another order than the code does now.
2. D2: the no-ID reader reads the run ID before it checks `end`, and gives this
   ID to `ended_run_read`. No ID at that point must not match a later run.
3. D3: read `default.table` (and `roles` for the old format) in the same
   `in_run` call that reads the queue and settings.

Write a test for each `Done when`. Show that each new test fails without its
fix. No other change. lead-4 is not for this issue.

## Lead

Check only: D1 to D3 and their tests, that these fixes break nothing that
worked, and the README gates. `changes needed` only for these. Put all else,
also older races, in the report as proposals.

## Change of developer (14:30 UTC)

The first developer of round 06 stopped on a usage limit. Its code and tests for
D1 to D3 are in the worktree, not checked. Read the parts of the diff for D1 to
D3 first, not the whole diff. Keep what is right, finish what is missing, then
do the tests, the proof that each new test fails without its fix, the gates and
the handoff. The other parts of the diff passed earlier audits: do not change
them.
