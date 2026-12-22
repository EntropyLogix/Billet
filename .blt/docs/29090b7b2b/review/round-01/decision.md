# Decision: B251, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Save direct acceptance from review

- Change: Let the same-round acceptance replace the old decision from `review` and from `claimed`. Keep the rule against replacing a different decision when the command is meant to create a new one.
- Where: `src/loop/accept.rs:534`, `src/store/review_write.rs:82,169`
- Done when: A test accepts a `changes needed` round while it is still in `review`, before `blt rework` and with no cruise stop. Check the reason, skipped changes, closer as the next step, no pending journal, and a later registry write. Keep the tests for `claimed` and for an issue with no round.

### D2 (P1) Check the handoff code before accepting the round

- Change: Check that the live worktree is still the handoff code on the `changes needed` path, including when the command locks the registry to save acceptance. If it does not match, refuse without saving acceptance or clearing the stop.
- Where: `src/loop/accept.rs:534-544,895-913`
- Done when: A test edits code after the handoff, then tries accept on the `changes needed` round. The command refuses with a next step, and the issue, decision and stop do not change. The unchanged code path still reaches the closer.

### D3 (P1) Protect later decision text during recovery

- Change: Give the replacement journal the exact original decision as well as the new one. Replace only that original text; if the saved result is already there, finish the rest of the write. Refuse on other text and keep it.
- Where: `src/store/review_write.rs:107-112,169-174`
- Done when: Fault tests interrupt replacement, prove normal retry saves the reason and skipped changes once, and prove that a later edit to the decision is not lost on retry.

### D4 (P1) Resume cruise after a saved acceptance

- Change: Clear or ignore a `changes needed` stop for the accepted round even when another write recovered the journal first, or when the first attempt to remove the stop failed. Do not clear a different stop or record acceptance twice.
- Where: `src/loop/accept.rs:778-798,958-963`, `src/loop/engine.rs:761-764`, `src/loop/engine/driver.rs:412-414`
- Done when: Tests cover a direct retry, recovery by an unrelated write before retry, and stop removal that fails once. Status and cruise go to the closer for the saved round without a duplicate note. A different stop stays in place.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All four lead findings need changes. |

## Decided by the person

No new contract text or scope decision is needed. Keep the stop option and the existing authority for the person or navigator; save the reason and skipped changes, end `claimed` status and go to the closer; allow direct accept on the last `changes needed` round; keep the no-round refusal and pass the full test suite.

## Sources

`audit-lead.md` was the only report used: `lead-1` to D1, `lead-2` to D2, `lead-3` to D3, and `lead-4` to D4. No other reports were present or in progress.
