# Audit: B298, round 04 (lead)

## Verdict

changes needed

## Code state

`Code:` says the handoff matches the worktree: HEAD `fa38d30e8fbeeacb4229839f18f33db5f24c458b`, diff fingerprint `5b5f73bc9f61`, and untracked fingerprint `cfd11eaad4f3`. I read the worktree diff and `src/loop/write_dirs.rs`.

## Reports used

I used the round 04 handoff and the round 03 lead decision. `blt-loop status B298` showed no other finished or in-progress auditor report to use.

## Findings

### lead-1 (P3) Document the navigator exception for refused write entries

- Kind: normal use
- Where: `loop/README.md:552-553`.
- Problem: The new write-directory section says that a refused entry stops each command that starts or prints a role. The accepted round 02 decision records an exception for `navigate` and `navigate load`: they continue and print a warning. `src/loop/navigate.rs:2632-2640` implements that exception, and `loop_write_dirs_refused_entry_only_warns_the_navigator` passes. The README therefore gives a person the wrong result for a normal navigator command.
- Reproduce: Configure `write` for the project as `["nowhere"]`, run `blt-loop navigate`, and observe the warning and navigator output. Read the sentence at `loop/README.md:552-553`, which says that the command stops.
- Expected: State that `navigate` and `navigate load` continue with the warning, while role starts and `work` refuse the project. Keep the `Next:` behavior in the command output.

## Verified claims

- Contract point 1, setting and form: checked by reading `src/loop/config.rs:670-715` and `src/loop/write_dirs.rs:101-145`, then by `cargo test -q --test cli loop_write_dirs` (14 passed). The global resolver reads only the global loop file, checks object/list/text/control-character form, resolves links, and reports refused entries.
- Contract point 2, repository access is unknown: checked by the source test `loop_write_dirs_come_only_from_the_global_loop_file`, which passed in the targeted run. The test puts `write` in `.blt/loop.json` and `.blt/config.json` and observes no access.
- Contract point 3, refused paths and refusal messages: checked by `loop_write_dirs_refuse_wide_and_hidden_paths`, `loop_write_dirs_refuse_a_path_with_a_tab_or_a_newline`, and `loop_write_dirs_refused_entry_stops_session_start_and_calls_no_agent`, all passed. The source checks missing paths, non-directories, top directory, home and its parents, project-root parents, hidden home directories and descendants, and real paths with tab or newline. Role starts and `session start` call `write_dirs::refuse` before starting an agent. The navigator exception is covered by the accepted round 02 decision and `loop_write_dirs_refused_entry_only_warns_the_navigator`.
- Contract point 4, agent options and headers: checked by the source in `src/loop/session/process.rs:102-210`, `src/loop/session/worker.rs:83-92`, and the passing tests for claude, agy, codex new and resumed sessions, no-option agents, audit and closer headers, and read-role headers. Extra directories are only added for `dev` and `closer`.
- Contract point 5, read-role instruction: checked by reading `loop/roles/common.md:26-29`. It contains the required Basic English sentence and asks for no more access.
- Contract point 6, Git directory warning: checked by `loop_write_dirs_warn_about_the_git_directory_of_a_linked_worktree`, including a linked worktree, an allowed common Git directory, a normal repository with a separate Git directory, and a repository whose common directory is inside the extra directory. The test passed.
- Contract point 7, visible access: checked by `loop_write_dirs_show_in_the_preparation_stop`, `loop_write_dirs_show_in_config_with_an_invalid_global_file`, and the header tests. The targeted tests passed. `config --show` and the preparation stop use `Write dirs:` lines and Git warnings from the shared resolver.
- README and help: checked by reading `README.md`, `loop/README.md`, `loop/roles/config.md`, and the help sources. The write setting is documented. The finding above is the remaining README mismatch with the accepted navigator exception.
- Contract notes: the handoff has `Contract notes: None`, so no contract-note item is missing.
- Files: checked by the targeted tests and by reading the resolver. Missing, unreadable, linked, ordinary, empty and duplicate directory cases are covered by the existing tests or the resolver's branch behavior.
- Mid-change tool failure: not used here because this change does not write project files during resolution. Git discovery failure is handled by `git_line` returning no warning.
- Parallel work: not used here because the resolver has no shared mutable state and each session has its own `info` file.
- Repository cases: checked by the linked-worktree and separate-Git-directory tests. Submodules and nested checkouts are not used by this change.
- System cases: Linux path cases, links, tab and newline names were checked. Windows drive-root behavior was not run on this host. The source uses `Path::parent().is_none()` for the drive-root rule.
- Restart and stop: codex resume keeps the same encoded write list in `info`; this is covered by the codex session test. A changed global file is read by the next role start through `resolve`.
- Mutants: the round 04 handoff's mutants for tab/newline refusal, session-start refusal, read/write headers and separate Git directories were checked by their named tests in the targeted run. The earlier round mutants for the remaining contract points remain covered by the tests listed above. The only surviving issue is the documentation mismatch in `lead-1`.
- Gates: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` passed. The full suite reported 1103 passed, 1 ignored, 0 failed.

## Scope advice

- Keep the global-only setting, the refusal list, and the dev/closer-only write access as implemented.
- Update the write-directory README sentence to include the accepted navigator warning exception.
- Keep the current preparation-stop and `config --show` behavior.

## Not verified

- Windows-specific path canonicalization and drive-root output were not run on this Linux host. The implementation uses the platform path API and the required parent check.
