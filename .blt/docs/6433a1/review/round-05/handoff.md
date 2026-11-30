# Handoff: B34, round 05

## Summary

Round 05 fixes D1–D3 of the round-04 decision. In branch mode, step 4
(remove the worktree) counts as done only when `git worktree list` in the
main checkout no longer lists the recorded worktree, not when only its
directory is missing (D1). A new test covers the merge proof when main
moved after the branch was removed (D2). In main mode, step 1 counts as
done when the closer's commit of the accepted change is on the main
branch, also with later commits on top; without it crew refuses before
any step and says that the accepted commit is not on main (D3).

## Changes

- D1: crew/bin/crew new `worktree_listed` (line 785) reads
  `git worktree list --porcelain` in the main checkout; `role_close`
  branch mode uses `worktree_listed && start=4` (line 906) instead of
  `[ -d "$WORKTREE" ]`. The other uses of the directory are unchanged:
  `uncommitted` still needs `[ -d "$WORKTREE" ]`, and the fingerprint,
  HEAD and `dirty` reads in the code check still run only when the
  directory exists. New test
  `crew_closer_removes_a_worktree_whose_directory_was_deleted`.
- D2: new test `crew_closer_resumes_after_removed_branch_when_main_moved`
  (steps 1–5, a commit `later` on main, then `Start: step 6 of 7`, then
  steps 6 and 7, issue closed). No code change.
- D3: crew/bin/crew — the first part of `check_code` (fingerprint match,
  the "not the code of the last handoff" refusal, the uncommitted-changes
  refusal) is now `handoff_code` (line 718); `check_code` calls it, then
  does the branch search as before. New `main_code` (line 781) is
  `handoff_code || accepted_on_main`, the same proof as in branch mode
  after the branch is removed (a commit in `BASE..main` whose change is
  the recorded `Change:`). Main mode, open issue (line 883): `main_code`
  or refusal "the accepted commit of ID (the accepted code of round NN)
  is not on main." with `Next: a person puts the accepted commit back on
  main and runs blt-crew close ID again, or returns it with blt rework ID
  --reason TEXT`. Main mode, closed issue (line 879): `main_code` or the
  point-8 refusal `closed_before_integration`. crew/README.md Role
  details (lines 221–228) describe main mode and the D1 rule.
  New tests `crew_closer_resumes_main_code_after_main_moved` (a) and
  `crew_closer_rejects_main_code_whose_commit_left_main` (b).
- D3 follow-on: in `crew_closer` (tests/cli.rs:9259) the amended closer
  commit is no longer on main, so the expected refusal is now the new
  message instead of "the commits of main are not the accepted change of
  round 01."
- D3 test (b) uses `git reset -q --keep HEAD~1`, not `--hard`: `--hard`
  also resets the tracked issue file `.blt/open/KEY.md` to the init
  commit, which changes the issue status and makes crew refuse for the
  status before the code check. `--keep` removes the closer's commit and
  its code and keeps the registry.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `crew_closer_removes_a_worktree_whose_directory_was_deleted` (tests/cli.rs:9394): `Start: step 4 of 7` at 9404, printed steps 4–7, all run; issue closed, `git branch --list b1` empty at 9417, only the main checkout in `git worktree list` (9418–9424). Mutant `[ -d "$WORKTREE" ] && start=4` at crew/bin/crew:906: this test FAILED (run by me). |
| D2 | `crew_closer_resumes_after_removed_branch_when_main_moved` (tests/cli.rs:9429): `Start: step 6 of 7` at 9441, issue closed after steps 6–7. Mutant `git rev-list -n 1 "$BASE..$MAIN_BRANCH"` in `accepted_on_main`: this test FAILED (run by me). |
| D3 (a) | `crew_closer_resumes_main_code_after_main_moved` (tests/cli.rs:9451): exit 0 with `Start: step 2 of 3` at 9460, printed steps 2 and 3 run, issue closed, log `Close the issue / later / Add code / init`, only the other issue's file untracked, then the "nothing left to do" refusal. Mutant `check_code "$(cd "$MAIN" && git rev-parse HEAD)"` in place of `main_code` for the open issue: this test FAILED (run by me). |
| D3 (b) | `crew_closer_rejects_main_code_whose_commit_left_main` (tests/cli.rs:9489): exit 2 with the full refusal and `Next:` (9499–9505); `Closer::state` (HEAD of main, branches, worktree list, statuses, handoff) unchanged at 9506; status `review`. |
| D3 README | crew/README.md:221–228 |
| Existing closer tests | `cargo test --locked --test cli crew_closer` → 18 passed (run by me) |

## Checks run

Run by me in /config/workspace/Billet-b34 after the last edit, each with
exit code 0:

- `cargo fmt --all -- --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked` (lib 11 passed, cli 94 passed)
- `cargo +1.89 test --locked` (lib 11 passed, cli 94 passed)

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b34
Branch: b34-closer-role
Fingerprint: HEAD 7924c48dd1ae39d382cb25f4ae6eb7c4406186e0 diff 7c9ef9113e96 untracked a9d9260afc3e
