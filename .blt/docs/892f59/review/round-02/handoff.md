# Handoff: B70, round 02

## Summary

Fixes D1, D2 and D3 of `.blt/docs/892f59/review/round-01/decision.md`. The long lines in `loop/roles/closer.md` and `loop/README.md` are wrapped again with the same words. Step 3 now says "If they pass, set GATED to NEW." A new closer test has the registry in a subdirectory (`main/sub`) and checks that a commit on main with only that registry's files makes the printed step 3 `git diff` print nothing. The step 3 pathspec is `':(glob,exclude)**/.blt/**'`, as in the changed contract.

## Changes

- `loop/roles/closer.md`: stop rule paragraph wrapped again (D1); words not changed.
- `loop/README.md`: the paragraph "On a conflict, a failed gate, ..." wrapped again (D1); words not changed.
- `loop/roles/closer-branch.md`: "If they pass, NEW is now GATED." is now "If they pass, set GATED to NEW." (D2).
- `tests/cli.rs`: the prose rule in `loop_closer` has the new sentence (D2). The body of `loop_closer_merges_again_when_main_moves` is now `closer_merges_again_when_main_moves(name, registry)`; the old test calls it with `main`, the new test `loop_closer_merges_again_when_main_moves_with_a_registry_in_a_subdirectory` calls it with `main/sub` (D3).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: closer.md lines | `awk 'length > 80' loop/roles/closer.md` → prints nothing |
| D1: README lines | `awk 'FNR>=390 && FNR<=420 && length>78' loop/README.md` → prints nothing; `cargo test -q --test cli loop_closer` → 31 passed (prose rules pass) |
| D2: one meaning for the GATED update | `grep -rn "NEW is now GATED" loop/ tests/` → prints nothing; `loop/roles/closer-branch.md:23-24`; prose rule `tests/cli.rs:11480`; `cargo test -q --test cli loop_closer` → 31 passed |
| D3: registry in a subdirectory, commit with only its files, step 3 `git diff` prints nothing | `loop_closer_merges_again_when_main_moves_with_a_registry_in_a_subdirectory` (`tests/cli.rs:11663`), assertion `tests/cli.rs:11689-11693` (`gate_files(&out, &gated)` is `""` after `moved(&c.other_file)`, where `other_file` is `sub/.blt/open/<key>.md`) |
| D3: the new test fails with `':(exclude).blt'` | Step 3 pathspec changed to `':(exclude).blt'` in `loop/roles/closer-branch.md` for one run, then the file put back: `cargo test -q --test cli loop_closer_merges_again` → the new test FAILED at `tests/cli.rs:11689`, `left: "sub/.blt/open/779ef3.md\n"`, `right: ""`; the old test passed. After the file was put back, `grep -c "':(glob,exclude)\*\*/.blt/\*\*'" loop/roles/closer-branch.md` → 2 (step 1 and step 3) |
| Contract: commit on main with only `.blt` files during the gates: no stop, gates do not run again | `tests/cli.rs:11689-11693`, for `main` and for `main/sub`; the failed merge and the rebase are in `moved`, `tests/cli.rs:11678-11686` |
| Contract: commit on main that changes code: rebase and gates again | `tests/cli.rs:11695-11701` (`code2.txt` committed on main, printed `git diff` prints `code2.txt`); then the merge and the other steps pass and the issue is closed, `tests/cli.rs:11703-11715`, for both registries |
| Contract: rule text (gate rule, merge again, stop after 3 failed merges, stop rule exception) | prose rules `tests/cli.rs:11473-11482` |
| Contract: closer stops after 3 failed merges | Rule text only, `tests/cli.rs:11482`. Not verified as behavior: the agent counts the merges; `loop/bin/loop` has no state for it (accepted in round 01 decision, "Rejected points") |
| Contract: rebase conflict and failed gate still stop at once | Text in step 2 and step 3 unchanged; prose rules `tests/cli.rs:11473` and `tests/cli.rs:11480` |
| Contract: gates from the README | see Checks run |

## Checks run

- `cargo fmt --check` → exit 0
- `cargo clippy --locked -q --all-targets -- -D warnings` → exit 0
- `cargo test --locked -q` → exit 0 (lib 11, cli 168 passed)
- `cargo test -q --test cli loop_closer` → 31 passed

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b70
Branch: b70-let-the-closer-rebase-again-when-main-moves-during-the-merge
Fingerprint: HEAD 4e5fee296bd7b59b519337bdc69d37e6c52cd081 diff 1e6cec00e618 untracked e69de29bb2d1
Change: c34c469aed8bc33712cb4b778ce8d9cdde822783
