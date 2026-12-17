# Handoff: B121, round 02

## Summary

Added the four tests requested in round 01 for the guards in B121. Every
guard and every production change from round 01 stays the same. No contract
change.

## Changes

- `tests/cli.rs`: add `loop_closer_conflict_gitlink_fix_back_to_base_hands_off_to_person`
  for D1, and `loop_receive_sets_skip_worktree_for_the_nested_merge`,
  `loop_receive_refuses_a_pr_path_that_overlaps_a_nested_root` and
  `loop_receive_refuses_a_pr_key_in_a_nested_root_path` for D2, D3 and D4.
  Add a test git shim branch so D2 reads the index flags at the fast-forward
  merge.
- No production code, role text or snapshots changed in round 02.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 test for the base-gitlink guard | `tests/cli.rs:19494` makes a conflict fix set the merged gitlink to the audited base value while main has another value, then runs `close --check-base`. It refuses with `touches a gitlink (submodule)`, keeps the saved state and leaves the issue in review. Mutant without `base.get(path) != Some(oid)` in `src/loop/close/git.rs` fails this test (`close --check-base` exits 0). |
| D2 test for the skip-worktree guard | `tests/cli.rs:39521` uses a real nested checkout and records `git ls-files -v` at the fast-forward merge. It sees `S <path>` during the merge, `H <path>` after the merge, and the nested checkout keeps its bytes, status and HEAD. Mutant where `set_nested_skip` returns `Ok(true)` without Git fails this test (the merge sees `H <path>`). |
| D3 test for the overlap refusal | `tests/cli.rs:39579` has a pull request path equal to a local nested root. `receive` stops with `main has changes that are not committed.` before any merge, keeps the local head, and leaves the nested checkout unchanged. Mutant without the overlap refusal in `src/loop/receive/preflight.rs` fails this test (the pull request merges first). |
| D4 test for the issue-key guard | `tests/cli.rs:39627` puts a local nested root under `.blt/docs/<pr-key>/`. `receive` stops with `main has changes that are not committed.` before any merge, keeps the local head, and leaves the nested checkout unchanged. Mutant without the key guard in `src/loop/receive/preflight.rs` fails this test (receive succeeds and merges). |
| B112 closer main moved with a submodule: gates run again and safe path goes on | `tests/cli.rs:18841` (`loop_closer_main_runs_the_gates_on_a_forward_move_with_a_submodule`) and `tests/cli.rs:18909` (`loop_closer_branch_finishes_a_move_with_a_submodule`) pass with real submodules. |
| B112 accepted gitlink change and unproved gitlink refusal | `tests/cli.rs:19339` (`loop_closer_branch_finishes_an_accepted_gitlink_change`) passes; `tests/cli.rs:18867` (`loop_closer_main_refuses_a_forward_move_with_an_unproved_gitlink`) passes. |
| B116 conflict fix touching a gitlink and unproved gitlink refusal | `tests/cli.rs:19394` (`loop_closer_conflict_gitlink_fix_from_main_finishes`) and `tests/cli.rs:19768` (`loop_closer_conflict_fix_that_adds_a_gitlink_hands_off_to_person`) pass. |
| B134 receive takes a pull request that overlaps a nested checkout without changing it | `tests/cli.rs:39471`, `tests/cli.rs:39477` and `tests/cli.rs:39483` pass with a real nested checkout; `tests/cli.rs:39669` and the other receive tests pass for refusal cases. |
| B158 round 06 note: accept lists an untracked nested repository once without git add | `tests/cli.rs:48923` (`loop_accept_lists_an_untracked_nested_repository`) passes. |
| Documentation and role text | Unchanged from round 01; full test suite passes with the updated snapshots. |

## Contract notes

None.

## Checks run

- `cargo fmt --all -- --check`: passed.
- `git diff --check`: passed.
- `cargo clippy --locked -q --all-targets -- -D warnings`: passed.
- `cargo test --locked -q`: passed (14, 0, 60, 639 passed and 1 ignored, 23).
- `cargo +1.89 test --locked -q`: passed (same counts).
- Mutant D1 (drop `base.get(path) != Some(oid)`): new test failed as required.
- Mutant D2 (`set_nested_skip` returns `Ok(true)`): new test failed as required.
- Mutant D3 (overlap refusal off): new test failed as required.
- Mutant D4 (key guard off): new test failed as required.

## Disputed

None. The round-01 assumptions stay as recorded in round-01/handoff.md; the
person approved these four tests and made no contract change.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b121
Branch: b121-support-submodules-and-nested-checkouts-in-blt-loop
Fingerprint: HEAD c4b13672eaf0e2b256d31e1c3dc4aa78948c48a1 diff bc5a4246e162 untracked e69de29bb2d1
Change: 243a6420c057dbff590188aa389607876adc5aaf
Change base: c4b13672eaf0e2b256d31e1c3dc4aa78948c48a1
Change tree: 8ad787c0a159d52b4154dec25e5007ef318f00aa
