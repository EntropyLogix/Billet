# Handoff: B151, round 03

## Summary

D1 of the round-02 decision is done: the rule in `loop/README.md` now names Git 2.40. No other text or code changed.

## Changes

- `loop/README.md:1003`: "Git 2.38" is now "Git 2.40" (the first Git with `git merge-tree --merge-base`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 Git version in the README | `grep -n "Git 2.38" loop/README.md` prints nothing. `grep -n "Git 2.40" loop/README.md` prints line 1003. `grep -rn "2\.38" loop src tests README.md` prints nothing. |
| Gates | `cargo fmt --check` and `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0. `cargo test --locked -q`: all ok, 408 passed in the cli test. |

## Contract notes

None.

## Checks run

- Gates as in the table: all exit 0.
- Not run: `cargo +1.89 test --locked`. Git older than 2.40 not tried.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b151
Branch: b151-stop-the-closer-refusing-a-clean-rebase-of-the-accepted-change
Fingerprint: HEAD 007678106522ab08af505a9d81697e20ad2ea626 diff 85e8a7445bd1 untracked e69de29bb2d1
Change: a728d362190673e1ba1b639fb76fa88e4a6ecd81
