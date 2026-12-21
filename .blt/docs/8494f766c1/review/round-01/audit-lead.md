# Audit: B245, round 01 (lead)

## Verdict

no findings

## Code state

The worktree matches the handoff: HEAD `3e037eda020aef5794c12fd2d791c797cbd73de9`, diff `7c187afc900b`, untracked `e69de29bb2d1`.
The diff from `git merge-base main HEAD` has three files. No new files. `git diff --check` passed.

## Findings

None.

## Verified claims

- `AGENTS.md:23` has the exact rule in the contract in Basic English.
- `git grep -nE '^\s*(//|/\*)' -- '*.rs'` found no match (exit 1). All matches of the wider `//|/\*` search were in strings.
- The diff in `src/loop/navigate/batch.rs` only removes a line that describes the check below it. The `tests/cli.rs` diff keeps both file setup steps in order at lines 58-70. The socket helper at lines 2980-2986 keeps the pair, write shutdown, peer drop and file descriptor conversion in order at both call sites. The names keep the Git and macOS reasons. `git log` shows that `8bdf66e` added the fourth comment, which the Rust grep also required removing.
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --quiet -- -D warnings`, `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` passed. Each full suite passed 1,005 tests, with 1 ignored.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe for an empty `.git` dir and a gitfile with a missing target. Git skipped the empty dir and found the outer repo; with the gitfile it stopped (exit 128). `loop_navigator_recovers_old_marked_journal` checks a missing stage, an empty marker and a file not made by the tool at `tests/cli.rs:61510-61526`. Unreadable files are not used here, because the diff does not add or change any file read.
- A failure in the middle of a change: checked by a probe in `loop_cruise_end_retry_and_second_reader`. The socket gives a write error, and the test checks the end file and offset stay in place until the retry (`tests/cli.rs:23755-23779`).
- Parallel work: not used here, because the diff does not change how loops share state or use `main`. The socket helper still shuts down its write end before a peer held by another process can affect the test.
- The repository: checked by a probe in a nested path under a Git repo. Moving the gitfile aside let Git find the outer repo again. Submodules, tracked file renames and long histories are not used here, because the helper only makes a local Git stop and the diff does not change a Git command or a repository operation.
- The system: not used here, because the test helper keeps the same `cfg(unix)` and socket calls, and the Git helper keeps the same short local paths and names. The Git probe used Linux and Git 2.43.0.
- Run stopped or started again: checked by a probe in `loop_navigator_recovers_old_marked_journal`. It kills the child after a publish, then checks recovery keeps the foreign file and clears the journal. The cruise test also checks retry after a failed write and after killing a reader.
- No behavior change, mutants: in a scratch copy, all three focused tests failed with exit 101 on the intended assertions. `broken_pipe_stdout_exits_zero` caught making `BrokenPipe` exit 1 instead of 0 (`tests/cli.rs:3004`). `loop_cruise_end_retry_and_second_reader` caught writing the offset before output (`tests/cli.rs:23761`). `loop_navigator_recovers_old_marked_journal` caught flipping the staged-file check: a refusal became success (`tests/cli.rs:51950`, called at line 61522). The Git fixture is test code, not a product path, and has the direct probe above. The rule text and comment removal need no mutants.
- No contract note IDs are open. `blt show B246` and `install.ps1:46-47` confirm the two PowerShell comments are already tracked as a separate proposal.

## Not verified

- No native macOS or Windows run. The audit did not test another Git version, long paths or a case-insensitive file system.
