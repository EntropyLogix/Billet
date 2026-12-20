# B228: round 06 (navigator, 2026-12-20)

## Developer

Rounds 02 to 05 found the same fault in one more place each time: a command
checks which run is there, and the run changes before the command uses its
files. Close the whole class now.

1. Do D1 of `review/round-05/decision.md`.
2. List each place in `src/loop/` where `navigate cruise` or `session wait`
   reads, writes or removes a file of the cruise run (events, offset, end,
   shown stops, queue, settings). Put the list in the handoff: place, what
   protects it.
3. Each such use goes through one helper: take the end lock, compare the run ID,
   do the read or the write, free the lock. Never hold the lock during a wait.
   Output to the terminal is under the lock only where the end is taken, as now.
4. If the run is gone or is a different one: take nothing, give no signal, print
   what the command already has and `Next: none`.
5. A start of a new run takes the same lock when it clears the old one.

Write the test from `Done when`. Keep the code small: B226 will build on this
helper. No change to the setting, the texts or the configurator.

## Lead

Check D1, the list of places in the handoff, the tests of rounds 03 to 05 and
the README gates. `changes needed` only if D1 is not fixed, if a place on the
list is not protected, or if this round breaks something that worked. Put all
else in the report as proposals.
