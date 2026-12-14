# Handoff: B160, round 02

## Summary

Turn off Git auto maintenance in temporary test repos. Keep the Billet checks as they are.

## Changes

- `disable_git_maintenance` writes and reads `maintenance.auto=false` and `gc.auto=0` in local config. CLI, prompt, shell, and unit fixtures use it.
- Set the keys after init, clone, or submodule add and before later Git calls. Linked worktrees read the config of their parent repo. Fake `.git` paths do not use the helper.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: shared setup | `src/loop/test_git.rs:4-37` writes with `git config --local` and reads each key with `--local --get`. The Linux full suite ran the checks in all creation paths. |
| D1: missed paths | `tests/cli.rs:7855` sets the keys in the plain loop repo; `9548`, `9748`, `9765`, and `9774` cover the linked worktree parents and bare clone. `928-958` covers a separate Git dir and a submodule. `28417-28452` covers fork bare repos and clones. `9815` uses the shared helper in `closer_git`. |
| D1: other fixtures | `tests/loop_prompts.rs:224-247`, `1532-1561` cover prompt recipe and direct repos. `tests/cli.rs:28261-28264`, `32171`, `32347`, and `34116` cover the repos created by shell fixtures. The three unit test init calls in `src/loop/` call the same helper. |
| D2: write `true` | A fresh copy changed only the helper's write to `maintenance.auto=true`. `cargo test --quiet --locked --test cli loop_review_loop -- --exact` failed before the first commit: `expected false, got true`. The copy was removed. |
| D3: session test cause | On `billet-mac` at `49c5ce0`, `tmp/remote/billet-mac-20261213-062732.log:328,439-440` shows `kill: -51955: No such process` followed by the failed `killed.success()` check. The saved session wrote group 51955 at 06:31:15; the fake agent wrote its PIDs at 06:31:16. The shell's `detach` returned `$!` without waiting for the child to make its group. This is a start race, not a Git failure. Current code uses `process_group(0)` and the test already waits for the fake agent's PIDs. |
| D3: closer test cause | On `billet-mac` at `49c5ce0`, `tmp/remote/billet-mac-20261213-085244.log:436-439` shows the second training continuation failing with `you have staged changes`. Four saved failures had a staged `new.txt`, two completed picks in `rebase-merge/done`, and no `rebase-merge/message`; `git fsck --full --no-dangling` found no missing objects. A Git-only linked worktree probe on the same host held `MERGE_RR.lock` with `git maintenance run --task=rerere-gc` during the first continuation. Git stopped with `MERGE_RR.lock: File exists`, left no rebase message, and gave the same staged-changes error on the next continuation. A control with maintenance off kept the message and finished the rebase. A separate Trace2 probe saw default `git maintenance run --auto --no-quiet --detach` launch `git rerere gc`, and no such child with maintenance off. |
| D3: isolated macOS runs | On `billet-mac`, Git `2.54.0 (Apple Git-157)`, each named test passed 20 of 20 runs with `cargo test --quiet --locked --test cli TEST -- --exact` on the revised files. The two tests' Billet checks did not change. |
| D3: full macOS runs | On `billet-mac`, `cargo test --quiet --locked` passed five runs in a row. The scratch copy matched all seven changed or new files. It used a writable `tmp`, a valid Git dir, the installed `gh` on `PATH`, `ulimit -n 10240`, and a local build dir. Earlier runs stopped on missing setup or lost SSH; none counted toward the five passes. |
| D4: Linux | `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, and `cargo +1.89 test --quiet --locked` passed. Both full runs had 13 library, 45 loop unit, 489 CLI, and 22 prompt passes, with one CLI test ignored. |
| D4: Windows | On `billet-win`, Git `2.56.1.windows.2`, `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, and `cargo +1.89 test --quiet --locked` all passed. SHA-256 matched for all seven changed or new files. The scratch copy was removed. |

## Contract notes

No contract notes were listed. The contract did not change.

## Checks run

The checks and results are in the table. `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b160
Branch: b160-fix-flaky-macos-cli-tests-with-long-git-histories
Fingerprint: HEAD 4069546ac16e02baccc40974bd13d2ef55cce36e diff c12d0d45a229 untracked e35ca20d638d
Change: 726a85907b0f82f359712a8f365c08c5c2c79277
Change base: 4069546ac16e02baccc40974bd13d2ef55cce36e
Change tree: 8bdd8c57c659d85f82c77b24ca2dbcc7cb8c8d62
