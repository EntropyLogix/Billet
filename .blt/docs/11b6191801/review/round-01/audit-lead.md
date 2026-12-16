# Audit: B152, round 01 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD `b19c6a7374664ee89cd2dd25374d0a289cf2ea87`, diff `b3b8198c7350`, untracked `e69de29bb2d1`. The diff from the merge base adds four tests to `tests/cli.rs` and changes no product code. Git status after the probes still shows only that test diff.

## Findings

None.

## Verified claims

- `git show 6327637^:loop/bin/loop` gives the four old cuts in the same order as `src/loop/close/conflict.rs:378,408,415,424`. Commit `6327637` removed the script before this work. I matched the cuts by what they do, not by the old line numbers.
- `tests/cli.rs:17323-17357` checks exit 2, the risk message and exact path, no conflict key, the file bytes, unchanged saved state, and no conflict state file or fix diff. The test at `17421` uses the first rebase. The tests at `17622`, `17659`, and `17695` use approval after a conflict.
- Each mutant changed one call in a copy to cut at the first `/` instead of the last `/`. `cargo test --locked -q --test cli NAME -- --exact` ran one test per cut. Each reached the refusal check.

| Old cut | Rust site | Test site | Result |
| --- | --- | --- | --- |
| `loop/bin/loop:2339` | `conflict.rs:378`, parents of ignored paths | `tests/cli.rs:17421` | Failed: the rebase did not give the ignored-file risk message. |
| `loop/bin/loop:2350` | `conflict.rs:408`, parents of added paths | `tests/cli.rs:17622` | Failed: approval returned 0, not 2. |
| `loop/bin/loop:2354` | `conflict.rs:415`, parents of deleted paths | `tests/cli.rs:17659` | Failed: approval returned 0, not 2. |
| `loop/bin/loop:2361` | `conflict.rs:424`, find the source of a move | `tests/cli.rs:17695` | Failed: approval returned 0, not 2. |

- No other mutant: the four cuts are the behavior in the contract. The diff shows the test-only scope. The gate runs show that the tests pass.
- Gates in the copy with the handoff diff: `cargo fmt --all -- --check` and `cargo clippy -q --locked --all-targets -- -D warnings` passed. `cargo test --locked -q` and `cargo +1.89 test --locked -q` each included the four new tests: 578 passed, 1 ignored, 0 failed.
- Files: checked by a probe. The first new test also passed with an ignored file made by the test with no bytes and mode `000`. A read before close gave `PermissionDenied`; close still refused for that path and left the file empty. A missing file is not used here, because the contract checks risk to a file that exists.
- Tool failure in a change: checked by a probe. `loop_closer_rebase_stops_on_git_failure_and_retries` forces a Git hook to fail, checks both tips, the issue state and the clean worktree, and then runs the rebase again.
- Parallel work: checked by a probe. The full test runs use separate repos made by `tests/cli.rs:37-63`. Other loops or changes to the real `main` are not used here, because each test uses its own `main`.
- Repository: checked by a probe. `loop_closer_conflict_gitlink_checkout_keeps_ignored_file` covers a gitlink in a linked worktree. The new tests use linked worktrees and split a move into delete and add commits. Nested checkouts and long histories are not used here, because the change tests path cuts, not checkout discovery or history size.
- System: another OS or Git version, long paths and a case-insensitive file system are not used here, because the four cases use short, lower-case paths in the existing Unix tests. Runs used Linux and Git 2.43.0.
- Stop and run again: checked by a probe. `loop_closer_conflict_requires_a_new_yes_when_the_first_stop_changes` rejects an old key and takes a fresh key for the new stop. `loop_closer_conflict_retry_allows_unrelated_deletion` shows that approval still works for an unrelated ignored path.

## Not verified

No open doubt about a contract point.
