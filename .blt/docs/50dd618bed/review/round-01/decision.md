# Decision: B121, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Test for the base-gitlink condition (lead-1)

- Change: add a test where the merged gitlink equals the audited base value and differs from main. Keep the guard.
- Where: `tests/cli.rs`, closer tests; guard in `src/loop/close/git.rs` `gitlink_proof`.
- Done when: the close is refused, and the mutant without `base != oid` fails this test.

### D2 (P2) Test for the skip-worktree guard (lead-2)

- Change: add a receive test that fails without the guard. Keep the guard.
- Where: `tests/cli.rs`, receive tests; guard in `src/loop/receive/take.rs` `set_nested_skip`.
- Done when: the mutant where `set_nested_skip` does nothing fails this test.

### D3 (P2) Test for the overlap refusal (lead-3)

- Change: add a receive test for a pull request path that overlaps a nested root but is not inside it. Keep the refusal.
- Where: `tests/cli.rs`, receive tests; `src/loop/receive/preflight.rs` nested branch.
- Done when: receive stops with `main has changes that are not committed.`, and the mutant without the overlap refusal fails this test.

### D4 (P2) Test for the issue-key guard (lead-4)

- Change: add a receive test for a nested root with an issue key of the pull request. Keep the guard.
- Where: `tests/cli.rs`, receive tests; `src/loop/receive/preflight.rs` nested branch.
- Done when: receive stops, and the mutant without the key guard fails this test.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

- Adam, through the navigator: take the lead's advice. Add the tests for lead-1 to lead-4. Keep every guard. No contract change.

## Sources

- `.blt/docs/50dd618bed/review/round-01/audit-lead.md`
