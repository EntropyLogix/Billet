# Lead: B98, round 02

## Question

Round 02 needs changes (no question about that): all of D1-D6 of round 01
are done, the gates pass, but there are four P3 findings: 2-1 (no test for
an unreadable subagent file), 2-2 (a round whose only session still runs
is not counted in the header), 2-3 (README says "no JSON line", the code
reads only the first `{` line of a file) and lead-1 (a subagent file with
no JSON is counted, an unreadable one gives `n/a`). Reports used:
`audit-2.md` and `audit-lead.md` in `review/round-02/`.

Before I write `decision.md`, please answer these scope points. Answer
with the number and your choice; "all as advised" is enough. No point
changes the text of the B98 description.

1. **How the report sees that a transcript file is not JSON** (handoff
   "Disputed", findings 2-3 and lead-1).
   - a. **(advised)** The first line of a file that starts with `{`
     decides (a rollout file can be 2 GB, so it is not read twice). The
     check is made for each file of the session, as the read check is: one
     bad or unreadable file gives `n/a` in the four cells of the session.
     README `### Report` says this rule.
   - b. A file is JSON when any of its lines is JSON (each file is read in
     full one more time).
2. **One unreadable file of a session gives `n/a` for the whole session,**
   not the sum of the other files (handoff "Disputed"). This is what D3 of
   round 01 says. Advised: accept, no change.
3. **A round whose only session still runs** (2-2). Design.md says "R is
   the highest review round in `sessions.jsonl`". Advised: change the code
   to the design (R and the `round NN` lines also from the lines of
   running sessions); the table, the sums and the times still leave
   running sessions out. No contract change.

## Answer

all as advised
