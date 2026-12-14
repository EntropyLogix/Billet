# Audit: B160, round 02 (lead)

## Verdict

accepted

## Code state

The worktree matches the handoff: HEAD `4069546ac16e02baccc40974bd13d2ef55cce36e`, diff `c12d0d45a229`, untracked `e35ca20d638d`. The diff against the merge base changes only test setup. The probes did not change either worktree.

## Findings

None.

## Verified claims

- D1: `src/loop/test_git.rs:4-37` sets both keys in local config and reads them back. The CLI and prompt tests and the three unit fixtures use that helper. The two named tests still check the same Billet behavior (`tests/cli.rs:13147-13188`, `16830-16929`).
- D1 probe: A Git wrapper checked seven CLI tests. It saw `maintenance.auto=false` and `gc.auto=0` at 38 local reads and at the commit, worktree, and fetch calls it checked. This covered the plain loop repo, separate Git dir, submodule, linked worktree parents, bare clone, fork and owner clones, merge clone, base shift clones, and nested repos.
- D2 mutant: In a scratch copy, the first loop at `src/loop/test_git.rs:24` set `maintenance.auto=true`. `cargo test --quiet --locked --test cli loop_review_loop -- --exact` failed at setup with `expected false, got true`. D1 used a probe. No other test checks changed, and the cause and run counts do not need mutants.
- D3 session cause: The old macOS log `tmp/remote/billet-mac-20261213-062732.log:328,439-440` shows `kill` could not find group 51955. The saved fixture on `billet-mac` recorded the group at 06:31:15 and the fake agent PIDs at 06:31:16. The shell `detach` at `49c5ce0:loop/bin/loop:7656` returned `$!` before the child set its group. The Rust port uses `process_group(0)` and waits for the worker. The current test waits for both fake PIDs.
- D3 closer cause: The old log `tmp/remote/billet-mac-20261213-085244.log:436-439` shows the staged-changes error on the second continue. On `billet-mac` with Git 2.54.0, a scratch linked worktree probe held `MERGE_RR.lock` after the first commit. Git left no rebase message and gave the same error on the second continue. `git fsck --full --no-dangling` passed. The control finished the rebase. The saved Git trace showed auto maintenance ran `git rerere gc`; a new trace showed `maintenance.auto=false` stopped the auto maintenance launch.
- D3 macOS gates: SHA-256 matched for all seven changed or new files on the mount. Each named test passed 20 of 20 runs with `cargo test --quiet --locked --test cli TEST -- --exact`. The saved terminal output (`f3708f`) shows five full runs in a row passed in the checked snapshot with writable `tmp`, a valid Git dir, `gh` on `PATH`, and `ulimit -n 10240`.
- D4 Linux and Windows: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, and `cargo +1.89 test --quiet --locked` passed on Linux. Both named tests also passed alone. `git diff --check` passed. The saved Windows gate output (`6f7514`) shows all four gates passed; both suites report 13, 46, 75, and 18 passes. The Windows run checked SHA-256 for all seven changed or new files before the gates.
- No `Contract notes:` IDs were listed.

## Not verified

- The Windows gates were not run again: SSH timed out. The audit used the saved gate output.
- The Mac audit did not repeat all five full runs. The live mount denied writes to `tmp`. A local root with links passed the unit suites, but two CLI tests that use `cp -R` could not write through links to the read-only mount (`tests/cli.rs:24193,24863`). These are not failures of the writable snapshot in the saved gate output.
