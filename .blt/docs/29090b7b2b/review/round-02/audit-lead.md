# Audit: B251, round 02 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: `HEAD 95e8048d5c80c0a50033e32cf401b3eaffe9fca5 diff e5e4872073fe untracked e69de29bb2d1`. `blt-loop fingerprint` gave the same result without warnings. I read the diff from the base, including all 11 changed files. There are no new files or contract notes. The worktree status did not change during the gates or probes.

## Findings

### lead-1 (P1) A queued answer can undo the next step after accept

- Kind: normal use
- Where: `src/loop/answer.rs:291-311`, `src/loop/accept.rs:889-913,973-1002`, `src/loop/engine/driver.rs:611-617,660-672,709-742`
- Problem: This is the case group for two answers to the same stop. `answer` saves a choice, clears the stop, and wakes the driver. Before the driver acts, `accept` can save acceptance and report the closer as next. The driver still acts on the first choice. A queued `rework` runs a new dev round; a queued `stop` takes the issue out of cruise.
- Reproduce: In a test cruise at a round-01 `changes needed` stop, stop the test driver and pause `answer B1 rework --reason "earlier choice"` at `BLT_LOOP_TEST_ANSWER_DRIVER_GATE`, after it saves its answer. Run `accept B1 --reason "take the round as is"`, then let the answer and driver run. Both commands exit 0; accept prints `Next: blt-loop close B1`, but dev writes round 02 and the closer closes round 02. Repeat with `answer B1 stop`: both commands exit 0, but cruise ends with `0 closed, 1 stopped` and B1 stays in `review`.
- Expected: One answer wins for that stop. If another answer is already saved, refuse accept before it writes and give the next step. Once accept succeeds, an old answer must not send the round back to dev or take the issue out of cruise.

### lead-2 (P2) A stop saved before the update still hides accept

- Kind: normal use
- Where: `src/loop/engine.rs:725-742,1075-1104,1112-1144`, `src/loop/status.rs:1267-1274`
- Problem: `accept` is added when a stop is made, but `status` prints the saved commands and next step as they are. A person who already has a `changes needed` stop still sees only `rework` and `stop` after the update, even though direct accept works.
- Reproduce: Start a test cruise at a round-01 `changes needed` stop. Use the old stop format: remove the accept command from the saved `commands` and set `next` to those two commands joined by `, or `. Run `blt-loop status B1`. The `Answer:` and `Next:` lines have no accept command. Direct `blt-loop accept B1 --reason "take the round as is"` exits 0.
- Expected: An active `changes needed` stop offers accept with `--reason TEXT` beside `rework` and `stop`, even if the stop was made before the update.

## Verified claims

- Contract and round-01 D1: `tests/cli.rs:14471` checks all three stop choices, the navigator reason, both changes not done, the move from `claimed` to `review`, and the round-01 close. `:58824` checks person accept from `claimed` outside cruise and the exact refusal with no round. `:58953` checks accept from `review` before rework, the old round's decision, no journal, a later registry note, and a real close. A probe confirmed an earlier scope decision and its sources stay in the file for both callers. An earlier stop format still lacks the new choice as in lead-2.
- Round-01 D2: `tests/cli.rs:59006` checks a code edit before accept, the refusal and next step, no change to the issue notes, decision or stop, and a close after the code is restored. A Git probe changed a tracked file at the second fingerprint check, under the registry lock (`src/loop/accept.rs:889,920-934`). Accept exited 2 with `B1 changed while it was checked.`; issue, decision and stop bytes stayed equal and there was no journal.
- Round-01 D3: `tests/cli.rs:60594,60649` stop the write after the decision rename. Retry with exact saved text finishes once; later text is kept and refused. Probes restored the exact old text and recovered the exact saved new text, and showed that a missing file is refused without changing the issue or losing the journal. Restoring the old text then finished the save.
- Round-01 D4: `tests/cli.rs:60706,60763,60543,14540,60517` check direct retry, recovery by another write, a failed removal, cruise close with a stale stop, and keeping a different kind of stop. Probes kept the same kind of stop from a different round and confirmed that `answer` refuses a stale stop after accept, with no change to the issue or decision. Status and cruise reached the closer in that case. This does not cover an answer saved before accept; lead-1 shows that case.
- Gates: `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet`, and `cargo +1.89 test --locked --quiet` passed. Each full run had 1016 passed, 1 ignored, and no failures. The full runs include the named tests and the flow snapshot.
- Mutants: sending same-round accept from `review` to audit instead of the closer was caught by `tests/cli.rs:58960`. Ignoring an old stop only for navigator acceptance was caught by `tests/cli.rs:60560`. Both were run in a copy. No mutant for D2, D3, the other stop cases, or decision text retention: those have direct probes. No mutant for text or gates.

## Not verified

The probes ran on Linux. I did not replay the developer's before-fix runs; the round-01 audit records those failures, and this round checks the current code.
