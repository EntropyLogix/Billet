# Questions: B68, lead, round 01

## Question

Round 01 of B68: verdict `changes needed`. Reports used: `audit-2.md` (finished) and my `audit-lead.md`. Gates pass.

Points that are not contract or scope points; my verdict, no answer needed:

- 2-1 (P2) accept: test `session start ID audit` on an issue claimed by `designer` and by `architect`.
- 2-2 (P2) accept: test with a profile where `audit.lead` differs from every other role.
- 2-3 (P3) accept: in `status` and `dev` the decision line gets the label `Contract audit decision:`; `Contract audit:` stays only for the `contract-audit.md` line.
- 2-4 (P3) accept: test a note whose reason, not decision, has "contract audit needed" (shows `not decided`).
- 2-6 (P3) accept: tests for the round check of the repeat rule and of `made_by`.
- lead-2 (P3) accept: read the decision from the first "preparation: " (a reason with "preparation: " now gives a wrong decision), with a test.

The one contract and scope point (2-5 and lead-1): when may a designer, architect or contract audit session start again in the same round? The contract names no rule; the developer added "only after a session of another role". Problems: (2-5) designer, architect, designer, … all start with no contract audit between them; (lead-1) after `changes needed` the person may change the contract by hand and run `blt unclaim` (the third choice of `Next:`), or answer "audit again" after the second `changes needed`, but the contract audit is then refused ("already exists").

- A (my recommendation): the contract audit starts again when a designer or architect session ended after the last contract audit, or when the issue is open and `contract-audit.md` says `changes needed` (the person changed the contract by hand). The designer or the architect starts again only after a contract audit with `changes needed` that ended after its last session. Other repeats are refused with "already exists".
- B: keep the developer's rule and fix only 2-5; after a change by hand the person runs `/blt-loop audit ID` by hand, and the supervisor text says so.
- C: no repeat rule for these three roles; only a running session is refused.

With A, I would add this point to the end of the `### blt-loop (loop/bin/loop)` part of the contract (exact text):

```
- `session start` starts a designer, architect or contract audit session again in the same round only in these cases: the contract audit after a designer or architect session that ended after the last contract audit, or when the issue is open and `contract-audit.md` says `changes needed` (the person changed the contract by hand); the designer or the architect after a contract audit with `changes needed` that ended after its last session. It refuses other repeats with "already exists".
```

and this line to `## Done when`, after "Tests cover the new `session start` cases and the `status` line.":

```
- Tests cover each allowed and each refused repeat of these sessions.
```

Answer with: A, B or C; and for A, "yes" to change the contract with this text (or your own text).

## Answer

A
