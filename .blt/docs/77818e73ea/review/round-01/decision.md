# Decision: B172, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Run again goes past a closed issue

- Change: from lead-1. An ID whose issue is closed does not stop the cruise run; cruise takes the next ID. Running the `Next:` command printed after a `changes needed` stop on a later ID goes on with that ID.
- Where: `src/loop/cruise.rs:460-468` (with `next_step_kind`, `src/loop/status.rs:707`); new test in `tests/cli.rs`
- Done when: a test with two IDs: first run closes B1 and stops on B2 with `changes needed`; the same command run again starts `Step: dev B2, ..., round 02` and closes B2. Today the second run prints only `Next: blt-loop close B1 --finish ...`.

### D2 (P2) Only a usage limit message from the agent starts the next agent

- Change: from lead-2. A role that ends with no handoff or decision and no usage limit message from the agent stops with `not done`, `Log:` and `Next:`. Limit words only quoted in the log (issue text, code, test output) do not start the next agent.
- Where: `src/loop/cruise.rs:165-216` (`usage_limit`), `src/loop/cruise.rs:277`; new test in `tests/cli.rs`
- Done when: a test where the dev agent prints text that quotes "usage limit" and ends with no handoff: output has `Step: dev ..., not done`, `Log:`, `Next:`, and no step of the next agent. The tests at `tests/cli.rs:12355` and `tests/cli.rs:12386` still pass.

### D3 (P2) Test: limit message but work done

- Change: from lead-3. Add a test where the agent writes its handoff (or decision) and its log has a usage limit message.
- Where: `tests/cli.rs`
- Done when: the test asserts `handoff written` (or the verdict) for the first agent and no step of the next agent; the mutant "usage limit check before `role_done`" in `run_role` makes it fail.

### D4 (P2) Test: closer ends, issue not closed

- Change: from lead-4. Add a test where the closer session ends and the issue is still open.
- Where: `tests/cli.rs`
- Done when: the test asserts that cruise gives a closer step that is not `closed`, a `Next:` line, and no step for the next ID; the mutant "`Role::Closer` always done" in `role_done` makes it fail.

### D5 (P3) Full command in the README example

- Change: from lead-5. The example reads `blt-loop navigate cruise B1 B2 --profile one`.
- Where: `loop/README.md:642`
- Done when: the line has the full command.

## Rejected points

| Point | Reason |
| --- | --- |
| none | |

## Decided by the person

- The navigator, who runs the loop for Adam this night with his leave, agreed to the lead's advice: D1 and D2 are in the contract as it is ("The same command after any stop goes on from the state that `status` gives", "then take the next ID", "ends with a usage limit message from the agent"). No contract point changed; no `blt update`. How D2 finds the agent's own message is for the developer.

## Sources

- `.blt/docs/77818e73ea/review/round-01/audit-lead.md` (lead-1 to lead-5; the only report of this round).
