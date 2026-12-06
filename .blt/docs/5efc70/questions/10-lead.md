# Lead: B98, round 01

## Question

Round 01 needs changes (no question about that): lead-1 (P1, a changed
test fails at random, so the full test suite fails), 2-1, 2-2, 2-3 (P2)
and 2-4 (P3). Reports used: `audit-2.md` and `audit-lead.md` in
`review/round-01/`.

Before I write `decision.md`, please answer these contract and scope
points. Answer with the number and your choice; "all as advised" is
enough.

1. **"started again" counts planned second sessions too.** The contract
   (Done when, design rule 3 under the table, architecture D12) says: a
   session started again is a second or later session of the same role in
   the same round. So a planned second pass, for example designer,
   architect and contract audit in round `00` after a contract audit with
   `changes needed`, is listed as "started again". The real report of B98
   shows `sessions failed or started again: 5 (designer 00 started again,
   architect 00 started again, contract-audit 00 started again, dev 01
   failed, dev 01 started again)`.
   - a. **(advised)** Keep the contract as it is in B98. If you want to
     change it, I add a proposal for a later issue.
   - b. Change the contract in B98: "started again" only for a session
     started after a failed or stopped session of the same role and round.
     I then show you the new text before `blt update`.
2. **Codex model of an answer from the last `turn_context`.** Architecture
   D6 says `payload.model` of the answer; the dev found that a real rollout
   file has no `model` in `token_usage_record`. Advised: accept, no change.
3. **`loop/SKILL.md` has `report ID`** (outside the contract text; an
   existing test needs it). Advised: accept, no change.
4. **`round NN: unrecognized verdict`** for a verdict text that blt-loop
   does not know (the design does not say). Advised: accept, no change.

For your information (no answer needed): for 2-4 I plan the change "a line
of `sessions.jsonl` whose time cannot be read is left out; the other
sessions are in the report; exit code 0".

## Answer

1 b, 2 as advised, 3 as advised, 4 as advised.

## Question

Point 1 b changes the contract. Here is the exact new text. May I run
`blt update B98` with it? Answer "yes", or give other words.
`decision.md` (D6) already has the change; the other changes (D1-D5) do
not change the contract.

1. Part "Change", the line under the table. Now:

   ```
     - sessions that failed or were started again: count, with role and round;
   ```

   New:

   ```
     - sessions that failed or were started again: count, with role and round. A session failed when its last line has an exit that is a number other than 0. A session was started again when it starts after a session of the same role and round whose last line has an exit other than `0` (a number other than 0, `stopped` or `gone`). A second session of a role and round after a session with exit `0` (for example the designer after a contract audit with `changes needed`) is not started again;
   ```

2. Part "Done when", the item for the lines under the table. Now:

   ```
   `sessions failed or started again: N (ROLE ROUND failed, ROLE ROUND started again)`,
   ```

   New:

   ```
   `sessions failed or started again: N (ROLE ROUND failed, ROLE ROUND started again)` (a test has a second session of a role and round after a session with exit `0`, and it is not in the line),
   ```

No other words of the description change. This text wins over design.md
(rule 3 under the table) and architecture D12, as the description says.

## Answer

yes
