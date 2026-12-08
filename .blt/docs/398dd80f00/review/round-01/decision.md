# Decision: B105, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Attach when any session has a pending question

- Change: Keep `work` attached to the running run when any session in `$STATE/sessions` has `question_pending` (as well as when any session is running), so `new_run` does not delete `$STATE/sessions` and break `session answer`. Add a test for attaching at the contract audit limit while a contract audit session has a pending question, and confirm `session answer` still works.
- Where: `loop/bin/loop:6732-6749` (`role_work`), `tests/cli.rs`
- Done when: At the contract audit limit with a pending question on `00-contract-audit`, `blt-loop work ID --rounds 5` attaches to the existing run and `blt-loop session answer ID <question-file>` succeeds.

### D2 (P2) Do not stop the old run before `work` validates profile, loop file, and agents

- Change: Move `read_loop_file` and `choose_roles` validation before `set_value "$RUN_FILE" state stopped`, so a refused `work` (for example an unknown `--profile`) leaves the running run unchanged and a later valid `work` still reports `run started <time> stopped at its limit of ...`. Add a test for a refused `work --profile <unknown>` at the limit followed by a valid `work`.
- Where: `loop/bin/loop:6732-6749` (`role_work`), `tests/cli.rs`
- Done when: After a refused `blt-loop work ID --profile <unknown>` at the review limit, `$RUN_FILE` still has `state=running`, and a valid `blt-loop work ID --profile other --rounds 4` prints `Run:   new` with the `run started <time> stopped at its limit of ...` line.

### D3 (P2) Treat unfinished needed preparation roles as not contract-audit-next

- Change: In `contract_audit_is_next`, return false when `preparation` marks `designer` or `architect` as `needed` and that role has no role note yet. Add a test where `preparation` needs both `designer` and `architect` plus `contract audit`, a prior contract audit has `no findings` at `1 of 1`, and only `designer` has a note: `work` must attach.
- Where: `loop/bin/loop:6649-6673` (`contract_audit_is_next`), `tests/cli.rs`
- Done when: The test passes and `work` attaches while a needed `designer` or `architect` has not reviewed the issue yet.

### D4 (P2) Add tests that catch the surviving running-session and partial-fix mutants

- Change: Add tests in `tests/cli.rs` covering: (1) `work` attaches at a limit while a role session is still running; (2) at the contract audit limit with `changes needed` and both `designer` and `architect` as authors where `architect` owns findings, `work` attaches after `designer` alone has a later note and starts a new run after `architect` also has a later note.
- Where: `tests/cli.rs` (`loop_work_starts_a_new_run_at_its_limit` or a sibling test)
- Done when: Both tests pass, and both mutants (dropping the running-session guard in `role_work` and dropping the `designer architect` partial-fix check in `contract_audit_is_next`) fail the test suite.

## Rejected points

| Point | Reason |
| --- | --- |

## Decided by the person

None (no contract or scope changes).

## Sources

- `.blt/docs/398dd80f00/review/round-01/audit-lead.md` (no other auditor reports)
