# Audit: B156, round 01 (lead)

## Verdict

changes needed

## Code state

The code matches the handoff: `HEAD ddb34e904f0405d0b96f1d66aa35a6b50bba6f9a diff f3fda256981f untracked e69de29bb2d1`. Git status in the worktree still lists only the three files from the handoff. `git diff --check HEAD` passed.

An audit command made an empty commit (`f59b70d`) on `main` by mistake, not in the test copy. The ref is back at `ddb34e9`. The reflog records both actions. The code and registry files were not changed by that command.

## Findings

### lead-1 (P2) The close test misses writes to the handoff

- Kind: forced failure
- Where: `tests/cli.rs:15764-15784`
- Problem: Git status lists the same untracked paths even if their contents change. The test does not prove that the refusal leaves the repository unchanged.
- Reproduce: In a test copy, make the guard at `src/loop/close.rs:422` append a newline to `handoff.md` before it refuses. Run `cargo test --locked --test cli loop_closer_refuses_a_handoff_with_head_none -- --exact`. It passes, but the handoff grows by one byte.
- Expected: The test fails if the refusal writes to the handoff.

### lead-2 (P2) No report test catches sending `none` to Git

- Kind: forced failure
- Where: `src/loop/report/proof.rs:363-382`
- Problem: `report` hides Git stderr. A wrong call can leave the report text unchanged, so the tests miss it.
- Reproduce: In a test copy, make the `none` guard also require that Git cannot resolve the current HEAD. `cargo test --locked --test cli loop_report` still passes (17 tests). Run `report` after the first commit with the old `HEAD none` handoff. `GIT_TRACE2_EVENT` shows `git merge-base none main`, exit 128, while the report still says `commit: none`.
- Expected: The test fails if `report` passes `none` to Git as a revision, even after the first commit.

## Verified claims

- `close` in a new repo with a real `blt-loop fingerprint` refused with exit 2, empty stdout, and the exact message and `Next:` at `tests/cli.rs:15767-15779`. No Git error. The same handoff still refused after the first commit.
- `report` with a completed session and the same handoff printed `commit: none`, exited 0, and had empty stderr before and after the first commit. Git trace showed neither a revision argument `none` nor a Git error. `rg -n 'recorded_fingerprint|HEAD ' src/loop` and the callers show that `status` only compares the fingerprint and the closer uses the revision only after `close_checks`.
- Files (missing, unreadable, not made by the tool, empty): checked by a probe. Missing, unreadable and empty handoffs gave the existing refusal and `Next:`. A file with `Worktree:` and `Branch:` but no valid fingerprint also refused with `Next:`.
- A tool failing in the middle: checked by a probe. A Git wrapper set to fail `merge-base` and `read-tree` was never called for either command. The refusal came before any write. SHA-256 of the fixture files, including `.git`, and Git status matched before and after.
- Parallel work: checked by a probe. Two close runs refused while a separate process made another commit on `main` in the fixture. After it settled, `close` and `report` left the file snapshot and Git status unchanged.
- Repository cases (submodules, nested checkouts, renames, long histories): not used here, because the guards stop before Git checks the code tree, paths in it, or commit history.
- System cases (other OS or Git version, long paths, case-insensitive file system): not used here, because the new checks compare the exact HEAD token before opening the recorded worktree or asking Git for a revision. The probes ran on Linux with Git 2.43.0.
- Run again or stop in the middle: checked by a probe for a run again. Two close runs returned the same refusal and left the same snapshot. A stop in the middle is not used here, because the refusal has no write step to resume.
- Mutants for `close`: dropping `--reason TEXT` from `Next:`, using exit 1, and letting `git merge-base none HEAD` print an error all failed the close test. Appending a byte to the handoff did not fail it (`lead-1`).
- Mutant for `report`: testing the current HEAD as well as the handoff HEAD did not fail the report tests (`lead-2`). Mutants were made only in a test copy. Text rules need no mutant. There were no `Contract notes:` IDs to check.
- `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, and `cargo +1.89 test --locked` passed. Each full suite had 573 tests pass, 1 ignored. The named close test also passed on its own.

## Not verified

No other contract claims remain open. The system cases not run are listed above.
