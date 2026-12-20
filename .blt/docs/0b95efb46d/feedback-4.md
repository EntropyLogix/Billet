# B228: round 05 (navigator, 2026-12-20)

Developer: do only D1 of `review/round-04/decision.md`. Save the run ID in the
state of the issue when a cruise starts with it and when a running cruise adds
it. `session wait ID` uses that ID, not the ID of the run that is there now. If
the issue has no saved run ID (a run of an older version), keep the behavior of
today. Write the test from `Done when`. No other change.

Lead: the rest of the contract passed in round 04. Check D1, its test, the two
tests for old readers, and the README gates. `changes needed` only if D1 is not
fixed or if this fix breaks something that worked. Put all else in the report as
proposals.
