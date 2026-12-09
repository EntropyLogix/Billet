# Lead, B150, round 01

## Question

Round 01 needs rework for D1 (lead-1, P3: the guard test misses `/` in `[[:space:]/]`, `[]/]`, `[^]/]` and after `?`/`:`). Before I send it back, decide these points (audit: `.blt/docs/7243f07a47/review/round-01/audit-lead.md`):

1. lead-2 (scope). Two mutants that change the meaning of the rewritten regexes (`loop/bin/loop:2327`, `:2338`) pass all 21 `loop_closer_conflict` tests: an ignored path two levels down, and a conflict name with two `~`. The handed-over code is right; the gap is in the B116 tests. Advice: add these two tests in this round (same lines, small work). Yes (D2 in this round) or no (out of scope; you add a proposal)?
2. "Done when": the 9 tests on macOS CI, and CI on main green on all three systems. These can be checked only after main is pushed; no macOS awk here. Advice: keep them in the contract; the closer may close after the other points pass, and you check CI after the push and reopen if it is red. Yes, or another rule (for example: push the branch to CI before close)?

## Answer

1. Yes: D2 in this round.
2. Yes: keep them; the closer may close after the other points pass; I check CI after the push and reopen if it is red.
