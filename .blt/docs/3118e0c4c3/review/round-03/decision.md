# Decision: B192, round 03

## Verdict

changes needed

## Changes

The product code is right; D1 and D2 ask only for tests. Change product code only if a test needs it.

### D1 (P2) Test when a usage limit mark of an entry ends (lead-1)

- Change: Add tests for two rules of the code:
  - an agent with a usage limit in round 01 is tried again in round 02;
  - `blt-loop answer ID again` after `no agent left` lets the role start the agents of its list again.
- Where: `tests/cli.rs` (code: `used_prefix` and `process_answer` in `src/loop/engine/driver.rs`).
- Done when: one test fails when the key of the used mark has no round; one test fails when `again` does not clear the used marks; both pass with the real code; gates pass.

### D2 (P3) Test that the close lock is free after a closer start that starts no session (lead-2)

- Change: Add a test in which the engine has the close lock, but starts no closer session. The agent can be taken between the two steps, or the start can fail. The test shows that the lock is free after that: `blt-loop close` by hand of another accepted issue goes on at once.
- Where: `tests/cli.rs` (code: `Ok(false)` arm of the close step in `src/loop/engine/driver.rs`).
- Done when: the test fails when the `Ok(false)` arm does not release the lock, and passes with the real code; gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Verdict `accepted` of report 2 | Its claims on round 02 D1 and D2 are confirmed. Its D2 mutant removed the check before the lock and the release together, so it did not show that the release alone has no test (lead-2). It read the clearing of the marks by `again` but made no mutant (lead-1). It has no findings to judge. |

## Decided by the person

No contract or scope point needs a decision; the contract is not changed.

## Sources

- `.blt/docs/3118e0c4c3/review/round-03/audit-lead.md` (lead-1: D1, lead-2: D2)
- `.blt/docs/3118e0c4c3/review/round-03/audit-2.md` (no findings)
- `.blt/docs/3118e0c4c3/review/round-03/handoff.md`
- `.blt/docs/3118e0c4c3/review/round-02/decision.md` (D1 and D2 done)
