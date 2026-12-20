# B226: round 04 (navigator, 2026-12-20)

The contract is the full one again. B231 is closed: there is no split. This
file replaces the notes of 2026-12-20 that name B231 or only D4, D5 and D7.

## Developer

Do D1 to D7 of `review/round-03/decision.md`. D1 to D4 have one cause: the
command writes before it knows that all of it can go through. Fix the cause in
one place, for a live add, a live change and a new start:

1. Take the locks, then read the run again. If it ended, plan a new start.
2. Plan the whole command and check everything that can be refused: entries,
   the saved default table and its required roles (D6).
3. Prepare: write all new files under temporary names, and move old session
   files aside. Nothing that a reader uses changes here. On an error, undo it.
4. Publish with renames. On an error, put back the old files of all IDs.
5. Only after that: read and remove the ended run, and delete what was moved
   aside. An error here does not fail the command.

For D3 a reader must not mix an old `roles` file with a new `run` file: one
file says which version counts. Remove code that this makes unused. Look for
other paths with the same cause before the handoff, and name them there.

## Lead

This is the last planned round, so make one full check:

1. Check D1 to D7.
2. Go through each point of the contract and each line of `Done when` once, also
   with two commands at the same time. Report all findings now.
3. `changes needed` for a D1 to D7 that is not fixed, and for a fault that a
   person can meet in normal use and that breaks a point of the contract. Put
   other rare cases and new kinds of forced failure in the report as proposals,
   with no effect on the verdict.
