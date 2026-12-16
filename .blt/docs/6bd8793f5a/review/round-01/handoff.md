# Handoff: B140, round 01

## Summary

`receive` now copies the reports of a merged pull request to
`~/.local/state/blt-loop/receive/pr-N/` and removes its worktree. It prints
`Reports:` with that directory after `Merged:`. A stopped run with reports
keeps its worktree. A new run of the same pull request copies the reports of
older runs there and removes their worktrees, even if the pull request is
closed.

## Changes

- `src/loop/receive/audit.rs`: copy marker-listed report files from a worktree
  to the state `pr-N/` directory before removing the worktree. Side-by-side
  runs get the next free `round-XX` directory. Safe old worktrees lose their
  receive-made report files, their reports are kept, and `.blt/.lock` does not
  stop removal. Save old renumber commits before removing an old worktree.
- `src/loop/receive.rs`: after a confirmed merge, archive the reports, remove
  the worktree with `git worktree remove`, remove the work directory, and
  print `Reports: <state>/blt-loop/receive/pr-N`.
- `src/loop/receive/candidate.rs`: `import_old_renumbers` also reads the saved
  renumber commits from the common Git directory, so replacing an old renumber
  works when the local cache is gone and the old worktree is removed.
- `src/loop/receive/preflight.rs`: expose `path_same_or_inside` to the sibling
  module for the state directory boundary check.
- `loop/README.md`: describe report copying, worktree removal, stopped runs,
  and side-by-side older reports.
- `tests/cli.rs` and the `receive`/`receive-audit` snapshots: update old
  worktree expectations and cover the new behavior.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| After the merge, no receive worktree of that pull request is left and the reports are in `pr-N/` | `tests/cli.rs:37275` `loop_receive_merges_a_fresh_issue_pull_request`: `receive_worktrees()` is empty, the last `Reports:` path is `oxstate/blt-loop/receive/pr-7`, and `round-02` holds every report file. `tests/cli.rs:37586` also checks `git worktree list` has only main, and `tests/cli.rs:37648` checks the title contract is in `pr-8/round-01/decision.md`. |
| A stopped run keeps its worktree | `tests/cli.rs:37586` first run stops with changes needed: `reports` is inside the one kept worktree, `Reports:` names it, and `state/pr-7` does not exist yet. Existing stopped-run tests (`tests/cli.rs:41764`, `42376`, `42425`, `42450`, `42482`) still pass. |
| A second run removes the worktree of the first and keeps its reports | `tests/cli.rs:37586` second run merges: the first worktree is gone, `pr-7/round-01` has the first run's `changes needed` reports, and `pr-7/round-02` has the second run's `accepted` reports. `tests/cli.rs:41764` also checks `pr-7/round-01` and `round-02` stay after old worktrees are cleared. |
| The output names the reports directory after the merge | `tests/cli.rs:37275` and `tests/cli.rs:37586` check `Merged: #7` appears before the last `Reports:`. Snapshot `receive/take-accepted` stdout has `Merged: #7\nReports: <case>/xdg/state/blt-loop/receive/pr-7`. |
| Old renumber replacement still works after an old worktree is removed | `loop_receive_replaces_its_renumber`, `loop_receive_replaces_old_renumber`, `loop_receive_replaces_replayed_renumber` all pass. |
| Gates | `cargo fmt --all -- --check` ok; `cargo clippy --locked --all-targets -- -D warnings` ok; `cargo test --locked` ok (617 passed, 1 ignored in `tests/cli.rs`; 23 passed in `tests/loop_prompts.rs`); `cargo +1.89 test --locked` ok (same counts). |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: ok.
- `cargo clippy --locked --all-targets -- -D warnings`: ok.
- `cargo test --locked`: ok (617 passed, 1 ignored; `loop_prompts` 23 passed).
- `cargo +1.89 test --locked`: ok (617 passed, 1 ignored; `loop_prompts` 23 passed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b140
Branch: b140-clean-up-receive-worktrees-after-the-merge
Fingerprint: HEAD 3756530bb5198c92f5c4c8a227bebe884d82629f diff 6d977c5c26d6 untracked e69de29bb2d1
Change: e2eff675aa1ad56f4272405c66b82c4f71a15514
Change base: 3756530bb5198c92f5c4c8a227bebe884d82629f
Change tree: d2e0c219e24d20915fdc11ca93a9922b8c1dec26
