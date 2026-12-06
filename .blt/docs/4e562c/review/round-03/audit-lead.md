# Audit: B95, round 03 (lead)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B95`: matches the handoff (HEAD f43c1c587ada7519d47c113e245e31926d109937 diff 923370c3078f untracked e69de29bb2d1). Audited in `/config/workspace/Billet-b95`. Mutants ran in a copy in `/tmp/b95lead.*` (test binary rebuilt there after `cargo clean -p blt`, so `CARGO_MANIFEST_DIR` is the copy), removed at the end.

## Findings

### lead-1 (P3) The handoff says a test catches the D2 mutant, but it does not

- Where: `review/round-03/handoff.md`, Evidence, D2 ("The older `loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run` also failed with this mutant in my run").
- Problem: with the mutant `loop/bin/loop:5405` `git -C "$MAIN" branch -f "$BR" "$fp_old"` -> `:`, only the new D2 test fails. The older test passes: there the owner's commit is not on upstream, so the rebuilt tip is the tip of the first push and the put-back changes nothing.
- Reproduce: in a copy, the mutant above, then `cargo test --locked -q --test cli loop_contribute_again`: 3 passed, 1 failed (`loop_contribute_again_puts_back_the_branch_when_the_push_of_a_new_tip_fails`).
- Expected: handoff evidence names only the tests that fail with the mutant. No code or test change: the D2 test covers the point.

Finding 2-1 of report 2 reproduced by me: see "Verified claims".

## Verified claims

Gates (run by me in `/config/workspace/Billet-b95`):

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: 13 + 287 passed, 0 failed.

Previous decision (round 02):

- D1: done. `loop_sync_and_contribute_remove_the_lock_of_a_run_that_was_killed` (`tests/cli.rs:24643`): a detached worktree in `.git/blt-loop-fork/work`, a `.pid` with an ended process id and `blt-loop sync` / `blt-loop contribute ID`; asserts `Next: none` or `Pull request: `, the lock is gone, no `blt-loop-fork` in `git worktree list`.
- D2: done. `loop_contribute_again_puts_back_the_branch_when_the_push_of_a_new_tip_fails` (`tests/cli.rs:24605`): asserts exit 2, `blt-loop: git push to origin failed:`, `origin` has the owner's commit, local `contribute/KEY` is the first tip, no lock, no `pr edit`.
- D3: done as handoff text. The word "only" is no longer true: the `--force` mutant now fails two tests (below). More coverage, no finding.
- Rejected points of round 02: not checked again; the decision rejects them.

Contract notes (handoff "Contract notes"):

- CA1: done. `loop/bin/loop:4852` lists `worktree PATH (detached)`; `fork_lock` (`loop/bin/loop:4749-4767`) removes the worktree of a run that no longer runs; the D1 test covers it.
- CA2: done. `CONTRIBUTING.md:36-39`: after a conflict stop, take upstream's copy of the files of each issue closed upstream and fix only the files Git names.

Mutants (copy, one at a time, original put back and compared with `cmp` each time):

| Point | Mutant | Result |
| --- | --- | --- |
| Stale lock removed (CA1, D1) | `loop/bin/loop:4753` `kill -0 "$fl_pid" 2>/dev/null` -> `true` | caught by the D1 test |
| Failed rerun push puts back the local branch (Change 2, D2) | `loop/bin/loop:5405` -> `:` | caught by the D2 test only (lead-1) |
| Rerun push uses a lease (Change 2) | `loop/bin/loop:5400` lease -> `--force` | caught by two tests |
| Failed first push removes the branch this run made (Change 2) | `loop/bin/loop:5407` -> `:` | not caught: full `--test cli` 287 passed (report 2, finding 2-1, reproduced) |

Points without mutants: none new; this round changes only tests and handoff text.

Code read: `fork_push` (`loop/bin/loop:5393-5413`) deletes the branch it made when `fp_old` is empty, so the behavior of 2-1 is right; only the test is missing.

## Not verified

- `cargo +1.89 test --locked` (handoff: 13 + 287 passed): not run.
- Handoff "No change to `loop/bin/loop`" since round 02: there is no copy of the round 02 tree to compare with.
