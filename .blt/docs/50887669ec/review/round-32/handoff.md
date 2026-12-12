# Handoff: B129, round 32

## Summary

Stage 8 fixes D1 and D2 from round 31. Stage 9 did not start.

## Changes

- If `git worktree list --porcelain -z` exits with usage code 129, run it
  without `-z`. Show only the second call's errors. On other exit codes,
  keep the first call's errors and do not retry.
- Find the main registry when `git rev-parse --git-dir` fails but
  `git rev-parse --git-common-dir` finds the common directory.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: old Git | `tests/cli.rs:23143` makes Git refuse `-z` with usage text and exit 129. `status`, `dev` and `close` match in exit code, stdout and stderr on the shell, hand-off and binary. No Git usage text leaks. The `dev` handoff has the same bytes in the main checkout in all three modes. No real old Git was run. |
| D1: new Git and real errors | `locate_linked_worktree_uses_main_checkout_ending_in_newline` passes. `tests/cli.rs:23234` makes the list fail with exit 128. It checks exit 2, empty stdout, one copy of the Git error, and no retry. The five Git tests from round 31 also pass. |
| D2 | `tests/cli.rs:23192` fails only `rev-parse --git-dir`. All three modes match in exit code, stdout and stderr, name the main checkout in `Root:`, and write the same `design.md` there. The linked worktree has a copy of `.blt` but gets no document. |
| D1 and D2 mutants | In a scratch copy, no fallback fails `loop_git_registry_without_worktree_list_z`: hand-off `status` exits 2 instead of 0. The old `git_dir.is_some()` check fails `loop_git_registry_failed_git_dir_uses_main_checkout`: it writes `design.md` to the linked worktree. Both test runs exit 101. |
| Done when 2-4 and 10 | No golden files changed. Both full test runs passed, including the existing archive and closer goldens and CLI tests. The full session start table waits for stage 13. |
| Round 29 D1 and Done when 5-6 | Windows Clippy passed. No macOS or Windows runtime proof in this round. The round 29 CI proof stays open for the next CI run. |
| Done when 1, 7-9 and 11 | No changes to binaries in the package, install paths, the version warning, release files or prompts. Package, install and full prompt coverage were not verified in this fix round. |

## Contract notes

None in the role header. No contract change.

## Checks run

- `cargo test --locked -q --test cli loop_git_`: 8 passed.
- `cargo test --locked -q --bin blt-loop locate_linked_worktree_uses_main_checkout_ending_in_newline`: passed.
- `git diff --check`, `cargo fmt --check`, `cargo clippy --locked -q --all-targets -- -D warnings` and Clippy with `--target x86_64-pc-windows-msvc`: passed.
- `cargo test --locked -q` and `cargo +1.89 test --locked -q`: passed. Each run had 13 `blt-loop`, 23 library, 465 CLI and 26 golden harness tests pass.
- No commit, push, CI run or install from the branch.

## Disputed

None. The rejected points of round 31 were not changed.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b129
Branch: b129-port-blt-loop-to-rust
Fingerprint: HEAD 27af55f8fe197d7ac7e20eb554ab59f7ec3e4e71 diff 1e3b57007ece untracked 6b3164f8f928
