# Decision: B95, round 03

## Verdict

changes needed

## Changes

### D1 (P3) Test that a failed first push removes the branch this run made (2-1)

- Change: a test where contribute runs for the first time (no local `contribute/KEY` before the run) and the push to `origin` fails (for example a gate pushes another commit to `origin`'s `contribute/KEY`, as in `loop_contribute_again_puts_back_the_branch_when_the_push_of_a_new_tip_fails`): exit 2, `blt-loop: git push to origin failed:`, no local `contribute/KEY` after the run, `origin` keeps only the other commit, no `.git/blt-loop-fork`, no `pr create`.
- Where: `tests/cli.rs`, next to `loop_contribute_again_puts_back_the_branch_when_the_push_of_a_new_tip_fails` (`tests/cli.rs:24605`); `loop/bin/loop:5406-5407` (`fork_push`).
- Done when: the mutant `loop/bin/loop:5407` `git -C "$MAIN" branch -D "$BR" >/dev/null 2>&1` -> `:` fails the test; the handoff names the test and lists only the tests that fail with each mutant.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (handoff names a test that does not catch the D2 mutant) | Text of a past handoff; no code or test change. The D2 test catches the mutant. The "Done when" of D1 asks the next handoff to list only failing tests. |
| Report 2 "Not verified": no change to `loop/bin/loop` since round 02; `cargo +1.89 test` | No probe shows a problem; the gates the lead ran pass. |

## Decided by the person

No question in this round: no contract or scope point changes. The change above is a test only. Contract points changed: none.

## Sources

- `review/round-03/audit-2.md` (report 2, finished): 2-1 (D1).
- `review/round-03/audit-lead.md`: lead-1 (rejected), mutants and gates.
- `review/round-03/handoff.md`: "Contract notes" CA1 and CA2 `done` (checked in the lead report); "Disputed" items repeat round 02 decisions, no change.
- `blt-loop status B95`: report 2 finished; no other report in progress.
- `blt show B95` (Version 291f6c185b08c108), not changed.
