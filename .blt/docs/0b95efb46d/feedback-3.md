# B228: how to do round 04

From the navigator. D1 and D2 of round 03 are in the contract. Fix both with
one simpler design, not with more special cases.

1. Remove the rename claim: the `*.ended.*` directories and
   `cruise_end_claim_active`.
2. A reader takes the file lock `cruise.end.lock` before it checks the end. It
   holds the lock until it has printed the output and removed the run
   directory. If the reader dies, the system frees the lock, and the next call
   reads the same end.
3. Write the events offset only after the output is printed.
4. Each run has an ID in its directory. A reader keeps the ID it saw at its
   start. Under the lock it takes the end only if the ID is the same. If the
   end is gone or the ID is different, it prints only what it has and
   `Next: none`.
5. The start of a new cruise that clears an old run takes the same lock.
6. `navigate cruise` and `session wait` use one shared function for this.

Add a test for each `Done when` of D1 and D2. If this design cannot work, say
why in the handoff. No other change.
