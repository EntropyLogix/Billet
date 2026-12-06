# Handoff: B95, round 03

## Summary

D1 and D2 of the decision are done as two new tests in `tests/cli.rs`. D3 is text in this handoff. No change to `loop/bin/loop`. All gates pass.

## Changes

- D1: new test `loop_sync_and_contribute_remove_the_lock_of_a_run_that_was_killed`. It makes `.git/blt-loop-fork` with a worktree and a `.pid` whose first line is the id of a process that has ended (second line `blt-loop sync`, then `blt-loop contribute ID`). Each run removes the old worktree and the lock and goes on as normal; the lock is gone after the run.
- D2: new test `loop_contribute_again_puts_back_the_branch_when_the_push_of_a_new_tip_fails`. After the first contribute, upstream moves (`owner_issue`), so the rebuilt tip is new. A gate then pushes another commit to `origin`'s `contribute/KEY`, so the lease fails. Exit 2, `blt-loop: git push to origin failed:`, `origin` keeps the other commit (not the first tip, not the rebuilt one), the local `contribute/KEY` is still the first tip, no lock left, no `pr edit`.
- D3: text below, no code.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `loop_sync_and_contribute_remove_the_lock_of_a_run_that_was_killed` (sync output ends `Next: none`; contribute output has `Pull request: `; `.git/blt-loop-fork` gone; no `blt-loop-fork` in `git worktree list`). Mutant `kill -0 "$fl_pid" 2>/dev/null` -> `true` (`loop/bin/loop:4753`): the test fails (`loop ["sync"] failed: blt-loop: blt-loop sync runs in this repository (process PID).`) |
| D2 | `loop_contribute_again_puts_back_the_branch_when_the_push_of_a_new_tip_fails` (asserts: exit 2, push stop text, `origin` rev equal to the owner commit and not the first tip, local `contribute/KEY` equal to the first tip, no lock, no `pr edit`). Mutant: `loop/bin/loop:5405` `git -C "$MAIN" branch -f "$BR" "$fp_old"` -> `:`: the new test fails (`left == right`). The older `loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run` also failed with this mutant in my run |
| D3 | The mutant `--force-with-lease=...` -> `--force` is caught by `loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run` only. In `loop_contribute_again_stops_for_a_commit_on_origin_that_it_did_not_push` the stop comes before the push, so that test does not reach the lease. (I did not run the `--force` mutant again in this round; this is the code read of round 02.) |
| Gates | `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked` 13 + 287 passed; `cargo +1.89 test --locked` 13 + 287 passed; `./target/debug/blt check`: `registry is clean` |

## Contract notes

- CA1: done, as in round 02. The lock of a run that no longer runs is removed (`fork_lock`); the new D1 test covers a stale lock with a `.pid`.
- CA2: done, as in round 02 (`CONTRIBUTING.md`, "With `blt-loop`").

## Checks run

- Gates as in the table. No new code comments in the diff (added lines with `//` or `#` are only Rust attributes and two Markdown headings from earlier rounds).
- Mutants: run one at a time on `loop/bin/loop`; the original was kept in the project's `tmp/` and put back after each (`diff`: same). `tmp/` is removed.

## Disputed

- D1 mutant of round 02 ("lease from `ls-remote`" with the stop kept), D8 (`none)` branch of `finish_next`) and the items open from round 01 (absolute A13 path, the conflict stop words, no real `gh`): no change, as the decision of round 02 says.
- Rejected 2-2 (test for `the temporary worktree ... is gone`): no change, as the decision says.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b95
Branch: b95-send-issues-from-a-fork-with-blt-loop-contribute-and-sync
Fingerprint: HEAD f43c1c587ada7519d47c113e245e31926d109937 diff 923370c3078f untracked e69de29bb2d1
