# Audit: B112, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff f7ed4f004b41 untracked e69de29bb2d1. The probes and mutants did not change the worktree.

## Findings

### lead-1 (P2) A registry-only merge asks for new gates

- Where: `loop/bin/loop:1503`, `main_gate_status`.
- Problem: The log counts the merge's diff from the second parent. That diff can contain code that was already on main at handoff.
- Reproduce: Fork a side branch from `A`. Add `main.txt` on main in `B` and record a handoff there with an edit to a separate file. On the side branch, commit only `.blt/probe.txt`. Merge it into main with `git merge --no-ff`. `git diff --name-only COMMIT^1 COMMIT` for both new commits lists only `.blt/probe.txt`. The diff and untracked parts of `blt-loop fingerprint` stay the same. `blt-loop close ID` lists both commits but prints `Gates: run again`. The path log on line 1503 lists the merge because its second parent lacks `main.txt`.
- Expected: List both commits, go on, and print `Gates: still valid`.

### lead-2 (P2) The test does not check a new branch tip on the same base

- Where: `tests/cli.rs:14674-14689`, `loop/bin/loop:1864`.
- Problem: The test changes both the base and the tip before it tries to save. It still passes if the tip check alone is removed.
- Reproduce: In a copy, remove only the comparison of `gs_tip` with `BRANCH_TIP`. Run `cargo test --locked --quiet --test cli loop_closer_gate_commands_need_a_pending_check -- --exact`; it passes. In a branch probe, run `--check-base` when gates are due, then amend only the branch commit message and run `--gates-passed` without a new check. The base stays the same. The audit code refuses with exit 2; the mutant saves.
- Expected: A test checks that `--gates-passed` refuses after a tip change without a base change. The test fails if the tip check is removed.

### lead-3 (P3) The branch commit list names the wrong start

- Where: `loop/bin/loop:1852-1854`, `tests/cli.rs:14571-14579`.
- Problem: The list starts at the saved gate base, not always at the handoff.
- Reproduce: In branch mode, add a code commit on main, rebase, check the base and save the gate result. Add a `.blt` commit on main and rebase again. `--check-base` prints `Commits since the handoff:` but lists only the `.blt` commit. The code commit also came after the handoff.
- Expected: Name the gate base as the start of the list in branch mode. Keep the handoff label in main mode.

## Verified claims

- Main mode: `tests/cli.rs:14695-14740` checks the commit list, both gate results and the close. The cases with `true` and `false` follow the printed steps. `loop/roles/closer-main.md:3-6` tells the closer to stop on a failed gate. The tests caught mutants that count `.blt` paths or always keep the gates valid.
- Main mode: `tests/cli.rs:14745-14776` keeps gates due after a code revert, even when the same patch returns to the worktree. `tests/cli.rs:14808-14851` refuses a changed diff, changed untracked files or a new head outside the old history, without adding `Change:`. The tests caught a mutant for each of those three checks.
- Branch mode: `tests/cli.rs:14512-14619` covers both registry paths, both gate results, a failed gate, a saved base and a merge retry. The tests caught mutants that always keep the gates valid, count `.blt` paths or save the old base. `loop/roles/closer-branch.md:12-21` uses commands, with no hashes to copy.
- Branch mode: `tests/cli.rs:14634-14689` checks a save without a check and moves of main before or during gates. It caught saving the current main tip instead of the checked base and saving without checking the pending base or tip. Dropping only the tip check was not caught (lead-2).
- No mutant was needed for the merge and list probes, role text or gate commands. A second merge probe confirmed that the old head can be a second parent and that the new tree can then drop a code file even if every new commit matches its first parent for code.
- `sh -n loop/bin/loop`, `git diff --check` against the branch base, `cargo fmt --all -- --check` and `cargo clippy --locked --quiet --all-targets -- -D warnings` passed. `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` each passed 310 tests.
- No `Contract notes:` IDs were listed. The handoff has `None` in that section.

## Not verified

No open checks. The gate tests follow the closer steps; they do not start a closer agent.
