# Audit: B135, round 08 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 934482a, diff 44a863fd1710, untracked e69de29bb2d1). The work is not committed; I read it as `git diff HEAD` in `/config/workspace/Billet-b135` (the branch base is 934482a).

## Findings

None.

## Verified claims

- Gates (command, in the worktree): `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test -q`: 13 + 360 passed, 0 failed.
- Round 07 D1 (code + test + mutant): `receive_report_round` (`loop/bin/loop:5479`) saves the HEAD reflog of the report worktree to `report-commits`. It runs from `receive_run_audits` (`:5842`), after `receive_prepare_candidate` (all checkouts, the rebase and the renumber commit, `:5107-5321`) and before the agents. In the changes-needed path no HEAD move comes after it. `receive_prune_reflog_clear` (`:5634`) skips these commits; removal deletes `report-commits` (`:5688`). Test `loop_receive_removes_a_clean_worktree_after_a_rebase` (`tests/cli.rs:31832`) checks that the reflog has a `rebase` entry and that the worktree is gone after the next run. Mutant: the `report-commits` skip replaced by `false` → this test fails, the other 33 `loop_receive_` tests pass. Killed. `loop_receive_keeps_a_worktree_whose_reflog_holds_local_commits` passes.
- Round 07 D2 (code + test + mutant): the ref check (`:5647-5650`) reads all refs of `for-each-ref --contains` and needs one outside `refs/worktree/`, `refs/bisect/` and `refs/rewritten/` (these are git's per-worktree ref spaces). Test `loop_receive_keeps_a_commit_held_only_by_a_worktree_ref` (`tests/cli.rs:31858`): reports removed, worktree kept, the local commit is in its reflog. Mutant: the filter replaced by `grep -q .` (any ref is enough) → this test fails, the other 33 pass. Killed.
- Mutants ran in a copy of the worktree in a temporary directory, with its own fresh build (no shared `target`); the copy's `loop/bin/loop` was restored and matched the worktree (`cmp`).
- Contract points from earlier rounds (comment preview, no post without `yes`, one post on `yes`, one note command per finding, reports kept until the next `receive N` with the path printed): this round changed only the prune code; their tests pass in the full run. No new mutants for them: no change in this round.
- Documents: `loop/README.md`, `CONTRIBUTING.md` and `loop/roles/receive-audit.md` did not change in this round (handoff and diff). Read the receive parts again: Basic English, they match the code.
- `Contract notes`: none in the header and none in the handoff. No finding.

## Not verified

- Round 07 decision D2 says a reflog commit is also safe when it is an ancestor of a commit from D1. The code does not check that: a commit the person checked out that is an older commit of the PR (not visited by receive) keeps the worktree. Read in code, not run. This only keeps more worktrees, so no data is lost; a probe that checks out `PR head~1` in an old report worktree would confirm it.
