# Audit: B95, round 03 (2)

## Verdict

changes needed

## Code state

`Code:` line of `blt-loop audit B95 --extra 2`: matches the handoff (HEAD f43c1c587ada7519d47c113e245e31926d109937 diff 923370c3078f untracked e69de29bb2d1). Audited in `/config/workspace/Billet-b95`. Mutants and probes ran in a copy in a temporary directory (`/tmp/b95a2.*`), removed at the end.

## Findings

### 2-1 (P3) No test for a failed first push: the branch this run made is not removed

- Where: `loop/bin/loop:5406-5407` (`fork_push`, `else` branch `git -C "$MAIN" branch -D "$BR"`); contract Change 2: "On a stop, the local `contribute/KEY` is as before (removed only when this run made it)".
- Problem: no test covers a push that fails on the first contribute (no local `contribute/KEY` before the run). The mutant line 5407 -> `:` (the branch made by this run stays after the stop) passes the full `tests/cli.rs` suite (`cargo test --locked -q --test cli`: 287 passed). The code itself is right: my probe (below) passes on the code as handed off and fails with the mutant.
- Reproduce: in a copy, a test like `loop_contribute_again_puts_back_the_branch_when_the_push_of_a_new_tip_fails`, but with no first contribute: the owner commits `other.txt` (not on upstream), `move` is written, then `contribute` runs once. Result on the handed-off code: exit 2, `blt-loop: git push to origin failed:`, no local `contribute/KEY`, no `.git/blt-loop-fork`, no `pr create`. With the mutant at line 5407 the local `contribute/KEY` exists after the stop, and no test in the suite fails.
- Expected: a test for a first contribute whose push fails: exit 2, the push stop text, no local `contribute/KEY` after the run, nothing pushed by blt-loop, no `pr create`; the mutant above fails it.

## Verified claims

Gates (run by me in `/config/workspace/Billet-b95`):

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0.
- `cargo test --locked -q`: 13 + 287 passed, 0 failed.
- `./target/debug/blt check` (main registry) and `BLT_DIR=/config/workspace/Billet-b95/.blt ./target/debug/blt check` (branch copy): `registry is clean`, exit 0 each.

Previous decision (round 02):

- D1: done. `loop_sync_and_contribute_remove_the_lock_of_a_run_that_was_killed` (`tests/cli.rs:24643`) makes `.git/blt-loop-fork/work` as a linked worktree and a `.pid` with the id of an ended process and `blt-loop sync` / `blt-loop contribute ID`; asserts the run ends with `Next: none` or has `Pull request: `, the lock is gone, and no `blt-loop-fork` in `git worktree list`. Mutant `loop/bin/loop:4753` `kill -0 "$fl_pid" 2>/dev/null` -> `true`: the test fails (run by me).
- D2: done. `loop_contribute_again_puts_back_the_branch_when_the_push_of_a_new_tip_fails` (`tests/cli.rs:24605`): upstream moves (`owner_issue`), a gate pushes the owner's commit to `origin`; asserts exit 2, `blt-loop: git push to origin failed:`, `origin` has the owner's commit (not the first tip), the local `contribute/KEY` is the first tip, no lock, no `pr edit`. Mutant `loop/bin/loop:5405` -> `:`: the test fails (run by me).
- D3: done as text in the handoff. Note: the claim that the `--force` mutant is caught by `loop_contribute_again_does_not_replace_a_branch_that_moved_during_the_run` "only" is no longer true in this round: my mutant `loop/bin/loop:5400` `--force-with-lease="refs/heads/$BR:$fp_old"` -> `--force` fails both that test and the new D2 test (`cargo test --locked -q --test cli loop_contribute_again`: 2 passed, 2 failed). More coverage, so no finding.
- Rejected points of round 02: not checked again; the decision rejects them.

Mutants (copy of the repository, one at a time, original put back and compared with `cmp`):

| Point | Mutant | Result |
| --- | --- | --- |
| Stale lock removed (CA1, D1) | `loop/bin/loop:4753` `kill -0 ...` -> `true` | caught by the D1 test |
| Failed rerun push puts back the local branch (Change 2, D2) | `loop/bin/loop:5405` -> `:` | caught by the D2 test |
| Rerun push uses a lease (Change 2) | `loop/bin/loop:5400` lease -> `--force` | caught by two tests |
| Failed first push removes the branch this run made (Change 2) | `loop/bin/loop:5407` -> `:` | not caught: finding 2-1 |

Points without mutants: none new in this round; the round changes only tests and the handoff text. The behaviour of the first push stop is checked by my probe (finding 2-1).

Code read: in `fork_lock` (`loop/bin/loop:4749-4767`) a lock with no `.pid` (a run killed between `mkdir` and `fork_mark`) gives an empty `fl_pid`, so it is cleared and the run goes on as with a killed run.

## Not verified

- That `loop/bin/loop` and the documents did not change since round 02 (handoff: "No change to `loop/bin/loop`"). The mtime of `loop/bin/loop` is 16:20 UTC, after the round 02 submit; the handoff says mutants were put back by copy, which explains it. A diff against the round 02 working tree would confirm it; there is no copy of that tree.
- `cargo +1.89 test --locked` (handoff: 13 + 287 passed): not run by me.
