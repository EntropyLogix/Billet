# Audit: B36, round 02 (lead)

## Verdict

accepted

## Code state

The code matches the handoff: `HEAD 9ac7d2efce547ed5e372ecb53866711ed2b530d0 diff 11e517ffec45 untracked 6df743cbdc22`.

## Findings

None.

## Verified claims

- D1 is implemented and protected. `tests/cli.rs` test `crew_project_mode_worktree_starts_from_the_main_checkout_branch` creates a linked worktree whose branch is ahead of `main`, starts crew there, and asserts the new worktree uses the `main` tip and reports `made by crew from main`. Mutant: replacing the `main` branch argument to `git worktree add` with the starting checkout's `HEAD` made this test fail.
- D2 is implemented and protected. `tests/cli.rs` test `crew_project_mode_refuses_a_path_git_still_registers` asserts refusal before claim, no handoff, no issue branch, and successful retry after `git worktree prune`. Mutant: removing the stale-registration refusal made this test fail when `git worktree add` reached the stale path.
- D3 is implemented and protected. `tests/cli.rs` test `crew_project_mode_change_keeps_an_issue_in_progress` asserts that an issue started in checkout mode does not claim crew made its worktree and includes the sentence tied to the `Worktree:` line. Restoring the old `Crew mode: worktree` wording made the test fail on the placeholder check.
- Contract point 1 is covered by `crew_project_mode_refuses_an_invalid_section_with_every_problem` and the core `config_accepts_a_crew_object_and_no_other_key` test. A mutant removing the core `crew` object type check made `config_accepts_a_crew_object_and_no_other_key` fail.
- Contract points 2–5 are covered by the project-mode tests for no section, checkout mode, worktree creation, existing path or branch, stale registered path, invalid configuration, and mode changes while an issue is in progress. Mutating the no-section mode line made `crew_project_mode_without_a_section_and_in_checkout_mode` fail.
- Contract point 6 remains covered by the closer test set. Mutating the closer's linked-worktree detection caused the `crew_closer` suite to fail in the branch integration and removal cases.
- Contract point 7 is covered by `crew_config_role`, which checks confirmation-before-write instructions, preservation of other keys, rerun output, and `blt check`.
- Contract point 8 is covered by the project-mode tests and the documented `crew` sections in `SPEC.md`, `README.md`, and `crew/README.md`; the role text and configurator are present in `crew/roles/`.
- Gates run in `/config/workspace/Billet-b36`: `cargo fmt --all -- --check` passed; `cargo clippy --locked --all-targets -- -D warnings` passed; `cargo test --locked` passed (11 library tests, 112 CLI tests); `cargo +1.89 test --locked` passed (11 library tests, 112 CLI tests).

## Not verified

None.
