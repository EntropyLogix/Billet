# Decision: B172, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Closer work is done only after `close ID --finish`

- Change: from lead-1. The closer's work is done only when `status` no longer gives `close ID --finish` for the ID. A closer that ends before that is `not done` (or `usage limit`, then the next agent), and cruise does not take the next ID. A run again on a closed ID whose `status` gives `close ID --finish` does not go past it with no output: it runs the closer, or stops with that `Next:`. A closed ID with nothing left to do is still skipped (round 01 D1).
- Where: `src/loop/cruise.rs:163` (`role_done`, `Role::Closer`), `src/loop/cruise.rs:967` (`NextStep::Closed`), `src/loop/status.rs:692-694`; `tests/cli.rs:12567` (today asserts that the `--finish` step is not printed); new tests in `tests/cli.rs`
- Done when: a test where the closer closes the issue and does not run `--finish`: cruise gives no `closed` step for it, starts no step for the next ID, and gives `Next:` (or the next agent after a limit message). A test with a run again on such an ID: it does not print only the steps of the next ID. A test where the closed ID has nothing left to do: the run goes on with the next ID, as in `tests/cli.rs:12533`. The mutant "`Role::Closer` done when status is `closed`" (today's code) makes the first test fail.

### D2 (P3) The agent's own prose with limit words is not a limit message

- Change: from lead-2. A line of the agent's prose that starts with limit words and then goes on as normal text is not a usage limit message. The known short limit lines still match.
- Where: `src/loop/cruise.rs:652-653` (`starts_with_limit_statement` on any plain line), `src/loop/cruise.rs:679-700` (`usage_limit_bytes`); unit tests in `src/loop/cruise.rs`
- Done when: `usage_limit_bytes(b"Rate limited requests now get a clear message; I could not finish the handoff.\n", false)` is `false` in a test; the cases in `usage_limit_matches_real_agent_limit_messages` (`src/loop/cruise.rs:1102`) still pass.

### D3 (P3) Test: non-error JSON event with a top-level limit message

- Change: from lead-3. Add a test with a non-error JSON event that has limit words in a top-level `message` (or `result`, `error`) string: no usage limit.
- Where: `src/loop/cruise.rs:495` (`classify_json_event`, `Some(_) => false`); unit tests in `src/loop/cruise.rs`
- Done when: the test asserts `!usage_limit_bytes(br#"{"type":"agent_message","message":"usage limit reached"}"#, false)` (or the same with another top-level field); the mutant `Some(_) => true` makes it fail.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

- The navigator, who runs the loop for Adam this night with his leave, agreed to the lead's advice: D1 to D3 of round 02 are taken, and `blt rework` runs. No contract point changed; no `blt update`. D1 follows from the contract as it is ("its work is not done", "One close at a time", "goes on from the state that `status` gives").

## Sources

- `.blt/docs/77818e73ea/review/round-02/audit-lead.md` (lead-1 to lead-3; the only report of this round).
- `.blt/docs/77818e73ea/review/round-01/decision.md` (D1 to D5: done; see "Verified claims" in the report).
