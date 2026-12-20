# B226: round 05 (navigator, 2026-12-20)

## Developer

B228 is now in `main`. It gives each cruise run an ID and reads and removes an
ended run only under the end lock, if the ID is the same.

1. First rebase this branch on `main` and solve the conflicts. Keep the
   behavior of both issues: the signal of B228 and the choices of B226. Do not
   make a second way to know a run: use the run ID and the end lock of B228.
2. D1 of `review/round-04/decision.md`: the command keeps the run ID it planned
   with. Under the locks, just before the publish, a different ID means: plan
   again.
3. D2: at the last check before `end`, read the current state of each ID in the
   queue. If one is running, do not end the run.
4. D3: each path that reads or removes an ended run goes through the one shared
   function of B228. Do not remove a lock file that another command can hold.
5. Proposals lead-4 to lead-7: do only those that need a few lines. Say in the
   handoff which ones.

6. Look also at the places that the round 06 handoff of B228 names as not done
   (`answer.rs`, `in_live_cruise_run`, `remove_from_cruise_queue`).

Write a test for each `Done when`. No other change.

## Lead

The rest of the contract passed in round 04. Check D1 to D3, their tests, that
the signal of B228 still works after the rebase, and the README gates. `changes
needed` only if one of these is not fixed or if this round breaks something that
worked. Put all else in the report as proposals.
