# Handoff: B151, round 02

## Summary

The closer now uses `git merge-tree --write-tree` (the merge that `git rebase` does) in both checks of `same_change`. The two clean rebases of lead-1 are accepted. Three new tests cover D1, D2 and D3.

## Changes

- `loop/bin/loop`: `moved_tree` now makes a commit of each of the three trees (`tree_commit`, `git commit-tree`) and runs `git merge-tree --write-tree --merge-base`. It no longer uses `git apply`. Forward check: the accepted change merged into the new base gives the tip tree. Back check: the change of the commits (new base to tip) merged into the old base gives the accepted tree. Both are as in round 01; only the way of the merge changed.
- `loop/README.md`: the rule says the merge is `git merge-tree`, needs Git 2.38 or newer (older Git: only the hash counts), and a rebase over a main that already holds a part of the change is refused.
- `tests/cli.rs`: `closer_with_rebase` (the old helper takes lines as arguments); `assert_accepted`; five new tests (below).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 case A (apply has a conflict, rebase is clean) | `loop_closer_accepts_a_clean_rebase_when_the_apply_has_a_conflict` (tests/cli.rs): passes. With `moved_tree` of round 01 (`git apply --3way --cached`) it fails. Files are those of lead-1. |
| D1 case B (context repeats at another offset) | `loop_closer_accepts_a_clean_rebase_when_the_context_repeats_at_another_offset`: passes. With `moved_tree` of round 01 it fails. |
| D2 forward check | `loop_closer_refuses_a_rebase_that_undoes_the_change_of_main`: main changes line 1, the change line 7; after the rebase a commit puts line 1 back. The back check gives the accepted tree, only the forward check refuses. Mutant M2 (back check only): this is the one failing test of the 89 `loop_closer_` tests. Full code: passes. |
| D3 `.blt` left out | `loop_closer_leaves_the_registry_out_of_the_rebased_trees`: after the rebase a commit adds `.blt/docs/ID/extra.md`; the closer accepts. Mutant M5 (the `git rm` step of `code_tree` replaced by `true`): this test fails, one of 89. Full code: passes. |
| A different change still refuses | `loop_closer_refuses_a_rebase_that_adds_or_drops_a_line` and the new undo test pass. |
| Gates | `cargo fmt --check`, `cargo clippy --locked --all-targets -q -- -D warnings`: exit 0. `cargo test --locked -q`: all ok, 408 passed in the cli test. |

## Contract notes

## Checks run

- Gates as in the table: all exit 0.
- Fuzz probe (mine, 1500 random cases, seed 4, deleted after): of the clean rebases where the `Change:` hash differs, 1 of 31 passes both checks and 30 refuse in the back check; all 30 are cases where the diff of the new base to the tip is smaller than the accepted change, that is main already holds a part of the change. A tree cannot tell this from a shorter range (a base inside the branch), so it refuses, as before B151. Forward check: 0 refusals in these cases. I tried three other back checks (reverse merge, sorted set of changed lines, both merges): they refuse the same 30 cases or more. This limit is in the README.
- Not run: `cargo +1.89 test --locked`. Git older than 2.38 not tried: `git merge-tree --write-tree` is missing there, `moved_tree` fails, and the check falls back to the hash.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b151
Branch: b151-stop-the-closer-refusing-a-clean-rebase-of-the-accepted-change
Fingerprint: HEAD 007678106522ab08af505a9d81697e20ad2ea626 diff 06213ff0dc67 untracked e69de29bb2d1
