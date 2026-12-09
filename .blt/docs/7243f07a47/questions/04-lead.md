# Lead, B150, round 02

## Question

Round 02 did all of round-01 D1 and D2: gates pass (13 + 404 tests), mutants M2 and M3 are caught. Two P3 points are left. Decide each (audit: `.blt/docs/7243f07a47/review/round-02/audit-lead.md`):

1. lead-1 (scope). The same "cut to the first part" mutant on the other four rewritten lines (`loop/bin/loop:2339`, `:2350`, `:2354`, `:2361`) passes all closer tests. The handed-over code is right; the gap is in the B116 tests. Advice: no, not in B150 (B150 is P1 and blocks B108; the change on these lines is only `/` to `\/`); I add a proposal "Closer tests catch a change of meaning in the path cuts of the ignored-files check" and accept B150 now. Yes (my advice), or no (add the tests in B150, round 03)?
2. lead-2. The guard scanner does not see a regex after `=`, `==`, `+` or `return` (for example `x = /[^/]/`). Adding these places gives a false line in shell code (`loop/bin/loop:5674`); the script has no awk regex in these places today. Advice: accept as a known limit, no change. Yes (my advice), or no (fix it in round 03)?

If you say yes to both, the verdict is `accepted` and the next step is `blt-loop close B150`.

## Answer

1: yes. 2: yes.
