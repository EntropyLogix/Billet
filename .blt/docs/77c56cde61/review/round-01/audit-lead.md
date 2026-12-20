# Audit: B230, round 01 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff. The worktree diff contains only the two named test changes in `tests/cli.rs` and `src/loop/session_state.rs`. The production implementations are already present in `src/loop/work.rs:321-343` and `src/loop/session_state.rs:576-620, 782-792`.

## Findings

No findings.

## Verified claims

- Change 1, combined `run` state controls restart attachment. Checked by the CLI test `loop_work_attach_uses_the_combined_run_without_the_roles_link` and by reading `work.rs:321-343` plus `session_state.rs:782-792`. The test passed. In an isolated copy, replacing `roles_bytes().is_ok()` with `roles_file.is_file()` made the test fail with exit 101.
- Change 1, an older split state remains compatible. The same CLI test rewrites the state to a plain `roles` table and plain `run` settings, then checks attachment and the preserved codex role. The test passed.
- Change 2, a failed link stage removes earlier temporary files and preserves the saved run. Checked by `failed_link_stage_removes_the_earlier_temp_file` and by reading `publish_writes` cleanup at `session_state.rs:576-620`. The test passed. In an isolated copy, removing the cleanup loop made the test fail with exit 101.
- Named gates passed. `cargo fmt --all -- --check`, native clippy with `-D warnings`, Windows-target clippy with `-D warnings`, `cargo test --locked --quiet`, and `git diff --check` all exited 0.
- Files missing, empty, or not made by the tool: the missing `roles` link and the old plain files are checked by the CLI probe. Other malformed or unreadable file variants were not used here because this issue changes restart selection and failed-write cleanup, not file-format parsing.
- A tool failing in the middle of a change: checked by the unit probe with a directory at `roles.loop-link`. It confirms earlier temporary data is removed and the saved `run` bytes stay unchanged.
- Parallel work: not used here because the changed behavior is one local state transition and no concurrent coordination code changed.
- Submodules, nested checkouts, renames, and long histories: not used here because the contract concerns state files under one issue directory and the diff has no repository traversal changes.
- Another OS, git versions, long paths, and case-insensitive filesystems: not used here because the changed failure path uses the Unix symlink test and the repository gate already compiled all targets that are installed. No path-normalization code changed.
- A run started again or stopped in the middle: checked by removing the `roles` link and invoking `work` again, plus the failed publish probe. Both tests passed.
- Mutants: the combined-run condition mutant was caught by the CLI test. The failed-stage cleanup mutant was caught by the unit test. No separate mutant was needed for the old split state because it exercises the same fallback branch in the combined-run test.
- Contract notes: none.

## Not verified

`cargo +1.89 test --locked --quiet` from the handoff was not rerun because it is not a README gate. No other claim remains unverified for this review.
