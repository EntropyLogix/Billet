# Handoff: B116, round 11

## Summary

The closer hands gitlink cases to the person. A text conflict can still
finish after the person's yes and a gate pass.

## Changes

- Check the unmerged index and both the accepted and fixed changes for
  gitlinks. Save a stop for the round so that a later finish still refuses.
- Explain the stop in the closer steps and the loop guide.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: conflict touches a gitlink | `tests/cli.rs:15160-15240` has a gitlink conflict but no net change to that link in the accepted patch. The rebase stops with the old tip and a clean worktree. It gives no key and saves no yes. After a manual merge, both finish forms give the case to the person. |
| D1: accepted change touches a gitlink | `tests/cli.rs:15244-15314` has only a text conflict and an accepted gitlink change. The rebase gives the case to the person even with Git set to hide submodule diffs. Both finish forms refuse after a manual fix and merge. |
| D1: the fix touches a gitlink | `tests/cli.rs:15318-15351` adds a gitlink during the fix. The gate check gives the case to the person without saving a pass. The finish checks in `tests/cli.rs:14926-14944` show no report, no removal of the branch or worktree, and no close in all three cases. |
| The person must say yes; stop without yes | `tests/cli.rs:14948-14993` checks that the first stop restores the tip and index, saves no yes, and cannot finish. `loop/roles/closer-branch.md:29-50` requires a yes in the session for each fix and says to keep both sides where possible. |
| Yes, gates, finish, and a report | `tests/cli.rs:14997-15156` checks that finish needs a saved pass and a merge. It checks that both sides are kept, the report is committed on main, the branch and worktree are removed, and the issue is closed. |
| Failed gate stops the closer | `tests/cli.rs:15355-15417` runs a failed gate and checks that no pass is saved and finish refuses. A save for an old tip also refuses. |
| Ignored path safety | `tests/cli.rs:15753-15855,15962-16008` checks ignored paths on the first rebase and on retry, including gitlink paths. The main-only history case can still reach the text conflict and save a yes. |
| Live exchange with a person | Not verified. Tests call the same commands; they do not run a live closer session. |

## Contract notes

The person's decision from 2026-12-08 20:19:08 UTC is done: gitlink
cases go to the person. B121 covers automatic finish for those cases.
No contract note IDs were listed by the role.

## Checks run

- `sh -n loop/bin/loop` and `git diff --check`: pass.
- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: pass.
- `cargo test --locked --quiet`: 13 library and 351 CLI tests pass.
- After a change to role wording only: `cargo test --locked --quiet --test cli loop_closer`: 83 tests pass.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b116
Branch: b116-let-the-closer-finish-after-a-person-approves-a-conflict-fix
Fingerprint: HEAD e801d386934dd53973c670ea1e064a3b7e2cc282 diff db1ee7616eea untracked e69de29bb2d1
