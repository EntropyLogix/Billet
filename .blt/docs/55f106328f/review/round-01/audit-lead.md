# Audit: B298, round 01 (lead)

## Verdict

changes needed

## Code state

The handoff fingerprint matches the worktree reported by blt-loop (`HEAD fa38d30e8fbeeacb4229839f18f33db5f24c458b`, diff `3040509c5656`, untracked `bfadb158f1d9`). No other auditor report was present. I used the handoff, the architecture document, the contract, the code and the CLI tests.

## Findings

### lead-1 (P2) Refused write entries do not stop the navigator role

- Kind: normal use
- Where: `src/loop/navigate.rs:2631-2635`
- Problem: `navigate` prints `Role: navigator` and the project root after resolving the write directories, but it never calls `write_dirs::refuse`. A refused entry therefore lets the navigator role start without the required `blt-loop:` refusal and `Next:` line.
- Reproduce: with the global loop file containing `{"write":{"/config/workspace/Billet":["/"]}}`, run `blt-loop navigate` in the project. The command prints the navigator role header and does not print the refused-entry message.
- Expected: the command stops before the role header with the refused-entry message naming `/` and a `Next:` line to fix `write` in the global loop file.

### lead-2 (P2) `config --show` omits `Write dirs:` when the global loop file has a problem

- Kind: forced failure
- Where: `src/loop/config.rs:2324-2333`
- Problem: `settings_block` returns through `invalid_settings_tail` before the `write_dirs::resolve(...).lines()` call. A malformed global `write`, such as `{"write":[]}`, therefore produces loop-file problems without the required `Write dirs: none (not set)` line.
- Reproduce: create a global loop file with `{"write":[]}` and run `blt-loop config --show`. The output contains `Problems: - write: not a JSON object` but no `Write dirs:` line.
- Expected: `config --show` always prints the `Write dirs:` line and then the loop-file problem, including for a malformed global `write` value.

## Verified claims

- Setting and form checks: checked by a probe through `loop_write_dirs_form_problems_are_loop_file_problems`, which covers non-object, non-list, non-text, empty and control-character values. A mutant removing the control-character check was caught by that test.
- No repository access: checked by a probe through `loop_write_dirs_come_only_from_the_global_loop_file`, covering `.blt/loop.json` as an unknown key and a `write` key in `.blt/config.json` as no access.
- Refused paths and role-start refusal: checked by a probe through `loop_write_dirs_refuse_wide_and_hidden_paths`, covering missing, file, top directory, home, home parent, project-root parent, hidden home directory, contents of it and links to refused paths. A mutant removing the refusal branch was caught by that test. The navigator path is the exception reported as lead-1.
- Agent options: checked by probes through the Claude, Agy, Codex new-session, Codex resumed-session and no-option agent tests. A mutant removing worker decoding of the extra directories was caught by the Claude session test. The closer key is checked by the unit test, but no closer session is started by an existing test.
- Role headers and the read-role sentence: checked by `loop_write_dirs_show_in_role_headers`, the snapshots and `loop/roles/common.md`.
- Git warning: checked by `loop_write_dirs_warn_about_the_git_directory_of_a_linked_worktree`, including warning, explicit Git-directory allowance and main-repository cases. A mutant removing the allowed-directory check was caught by that test.
- Visible access and preparation output: checked by the valid `config --show` assertions and `loop_write_dirs_show_in_the_preparation_stop`. The malformed-config visibility case is lead-2.
- README and help: checked by reading the changed README sections and the unchanged command help. The help has no global loop-file key list.
- Gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and the full `cargo test` suite passed. The full suite reported 1098 CLI tests, 189 unit tests and 23 prompt tests with no failures.
- First-round files case group: missing, regular-file and empty-directory entries were checked by a probe. Unreadable and not-made-by-tool entries were not used here, because the resolver accepts existing directories and does not create them.
- First-round middle-failure case group: not used here, because this change adds read-only resolution and argument construction without a multi-file change transaction.
- First-round parallel-work case group: not used here, because the resolver reads one global file and does not coordinate registry writes.
- First-round repository case group: linked worktree Git-directory behavior was checked by a probe. Submodules, renames and long histories were not used here, because the new behavior depends on canonical paths and `git rev-parse`, not history traversal.
- First-round system case group: another OS, another Git version, long paths and case-insensitive filesystems were not used here, because the audit ran on Linux and no Windows runner is available.
- First-round restart case group: Codex resume was checked by a probe. A stopped or restarted run with extra directories was not used here, because no new run-state transition was added.

## Not verified

- A closer session's complete agent argument list with extra directories. The unit test covers the role key, and the worker path is shared with the developer, but no existing CLI test starts a closer session.
- Windows drive-root behavior. The implementation uses the platform root-parent check, but no Windows run was available.
- Git warning interaction with the temporary directory. The resolver receives the code worktree, while the temporary directory is added later by the worker.

