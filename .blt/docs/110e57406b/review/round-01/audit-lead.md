# Audit: B160, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `4069546ac16e02baccc40974bd13d2ef55cce36e`, diff `edd784b614c6`, untracked `e69de29bb2d1`. `git diff` against the merge base shows only additions to `tests/cli.rs`. The probes did not change either worktree.

## Findings

### lead-1 (P2) Some test repositories still run with default maintenance

- Kind: normal use
- Where: `tests/cli.rs:7862`, `9753-9777`, `9798-9827`, `28402-28452`; also `tests/cli.rs:957-966` and `tests/loop_prompts.rs:1504-1519`.
- Problem: Some plain init calls, bare repositories, clones, and submodules miss the shared setup. `closer_git` writes the same two keys itself instead of using `disable_git_maintenance`. Prompt tests also make repositories outside that helper.
- Reproduce: Run `cargo test --quiet --locked --test cli TEST -- --exact` with a Git wrapper on `PATH`. Before commits and worktree adds, and after clones and submodule adds, read each key with `git -C DIR config --local --get KEY`. For `loop_review_loop`, both keys were unset at the first commit. For `loop_linked_worktree`, both were unset at commits in `unregistered-main` and `bare-main` and at worktree add in the bare clone. For `loop_contribute_sends_a_local_issue_with_a_free_number`, both were unset at three commits in `fork`. For `separate_git_dir_and_submodule_keep_plain_discovery`, the `sep` repository had both keys but the submodule had neither. All four tests passed.
- Expected: Every new temporary test repository uses one shared setup to turn off automatic maintenance before it is used. A linked worktree can use its repository's config.

### lead-2 (P2) Tests do not catch maintenance being turned back on

- Kind: normal use
- Where: `tests/cli.rs:361`, `9822`, `13151-13187`, `16833-16919`.
- Problem: The two named tests pass even if the setup enables automatic maintenance.
- Reproduce: In a scratch copy, change both `("maintenance.auto", "false")` pairs to `("maintenance.auto", "true")`. Run each named test with `cargo test --quiet --locked --test cli TEST -- --exact`. Both passed; the Git wrapper saw `true` at commits in both tests.
- Expected: A repeatable fixture check fails if a new repository leaves maintenance on. Keep the two tests' checks of Billet as they are.

### lead-3 (P2) Required macOS proof is missing

- Kind: rare system
- Where: `blt show B160`, Done when 1 and 2; `handoff.md`, Evidence.
- Problem: The handoff names the helper but gives no proven cause for either test on billet-mac and no run counts there.
- Reproduce: Read the handoff's macOS proof row. `ssh billet-mac git --version` returned Git 2.54.0 (Apple Git-157). The three checkouts found on that host did not have the handed-off `tests/cli.rs` blob.
- Expected: Show what caused each test to fail on billet-mac, five full `cargo test --locked` passes in a row, and twenty passes in isolation for each named test on the code under review.

### lead-4 (P2) Required Windows gates have no result

- Kind: rare system
- Where: `blt show B160`, Done when 3; `handoff.md`, Checks run.
- Problem: The handoff reports only Linux gates. There is no proof of the README gates on Windows.
- Reproduce: Read the handoff. `ssh -o BatchMode=yes -o StrictHostKeyChecking=yes -o ConnectTimeout=5 billet-win git --version` timed out.
- Expected: Record passing Windows README gates for the code under review.

## Verified claims

- `disable_git_maintenance` writes both keys. The Git wrapper saw `false` and `0` at commits in both named tests. The session fixture uses `mode_project`. The closer fixture uses `closer_git`, not the shared helper.
- The separate Git directory check passed with both keys set in the right repository. The claim that setup covers every test repository did not hold (`lead-1`).
- Both named tests passed alone on Linux. The session test checks that a killed role cannot start again (`tests/cli.rs:13171-13186`). The closer test checks each conflict and the final close (`tests/cli.rs:16876-16919`). The diff did not change these checks.
- Linux: `cargo fmt --all -- --check`, `cargo clippy --quiet --locked --all-targets -- -D warnings`, `cargo test --quiet --locked`, and `cargo +1.89 test --quiet --locked` passed. Each suite had 13, 45, 489, and 22 passes in its groups, with one CLI test ignored.
- No `Contract notes:` IDs were listed.
- Files: checked by a probe. The empty fake `.git` in `git_boundary_stops_discovery` still worked. A missing or non-Git input to the helper is not used here: the helper runs after a Git creation command succeeds. The write failure below checks that a fixture does not go on if Git cannot write a key.
- Tool failure during a change: checked by a probe. Make `git config gc.auto 0` exit 79 in the session fixture. The test failed at `tests/cli.rs:367` before the first commit. The first key had been set. The scratch fixture has no all-or-nothing rule; it must stop before use.
- Parallel work: checked by a probe. The Linux suite ran its tests in parallel and the worktree status stayed the same. Other issues moving `main` are not used by this setup: it writes to each new test repository, not to the project checkout.
- Repository: checked by a probe. The Git wrapper checked submodules, linked worktrees, and a separate Git directory. A scratch repository with 131 commits showed no `git maintenance run --auto` child for two traced commits with the setting off, and one with `-c maintenance.auto=true`. Renames are not used by the setup, which only sets config at creation.
- System: checked by a probe on Linux (Git 2.43.0), including a long nested path with spaces. Other OS and Git versions were not tested on the handoff. File name case is not used by the setup; it does not compare names by case.
- Repeat or stop: checked by a probe. Two traced commits used the same config without starting maintenance. The named session test passed after it killed the role, and forced config failure stopped the fixture.
- Mutant: the maintenance setting changed to `true` in both setup paths, and the tests did not catch it (`lead-2`). No mutant for the unchanged Billet checks or for the platform run counts and handoff text.

## Not verified

- What made each test fail on billet-mac, the five full runs and twenty runs per test there, and the Windows gates. Run them on the exact revised worktree. The Linux Git trace proves how the setting works, not what caused the reported flakes.
