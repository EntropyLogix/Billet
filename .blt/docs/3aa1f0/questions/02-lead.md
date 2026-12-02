## Question

B56, round 01, lead auditor. Audit: .blt/docs/3aa1f0/review/round-01/audit-lead.md. Only the lead report is used (no other auditor reports). Gates pass; CLI and MCP `forget` work as the contract says.

Changes I will ask for (inside the contract, no decision needed):
- lead-1 (P2): add a test that catches a changed topic order (now `swap_remove` instead of `remove` passes the tests).
- lead-2 (P3): wrap README.md:77 (96 characters) like the rest of the paragraph.

Please decide two scope points:

1. Agent workflow text (`blt start` output, SPEC.md:412-414) names `blt remember` and `blt recall` but not `blt forget`. The contract does not list it. Add `blt forget TOPIC` to that text in B56?
   My recommendation: no, not in B56. It adds tokens to every session and is not in the contract; if you want it, make it a new issue.
2. "Other topics stay the same": after `forget`, memory.md is written again in the normal form (a hand-edited file loses extra blank lines and gets `> ` after `>`). Content and order stay. `remember` does the same. Is this enough for point 1?
   My recommendation: yes, accept it; no change.

Answer each point with yes or no (or your own text).

## Answer

1. No, not in B56. I will add a separate issue for it.
  2. Yes, accept it. Content and order stay the same; no change.
