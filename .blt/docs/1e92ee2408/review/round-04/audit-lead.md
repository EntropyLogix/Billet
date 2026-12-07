# Audit: B112, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff e8d29cbf1101 untracked e69de29bb2d1`.
The worktree still has the same six changed files and no new files.

## Findings

### lead-1 (P1) Finish uses a pass for code that changed without a commit

- Where: `loop/bin/loop:1537-1555,1595-1600,1836-1854,2037-2042`.
- Problem: `--gates-passed` checks the diff and untracked parts of the pending fingerprint, then saves only HEAD. Finish checks commit history, not the saved worktree state. A file outside the accepted change can change after the pass and make the same gate fail, but finish still closes the issue.
- Reproduce: In a new Git repo in a temp dir, start the closer in main mode and commit the accepted patch. On `main`, add and commit `gate-input.txt` with `bad`. Write `good` to that file without a commit. Start close again: it says `Gates: run again`. Run `test "$(cat gate-input.txt)" = good` and save the pass with `--gates-passed`. Write `bad` back without a commit. HEAD stays the same, the diff fingerprint changes, and the gate now exits 1. Run the printed finish command: it exits 0 and the issue is `closed`.
- Expected: Finish must not use the old pass. It stops before changing HEAD or the issue and tells the closer how to run the gates again.

### lead-2 (P1) A registry commit after the accepted commit makes valid gates due

- Where: `loop/bin/loop:1476-1487,1547-1555`; `tests/cli.rs:14958-14975`.
- Problem: The commit search can find the accepted patch in the range that ends at the later `.blt` commit. The range has two commits, so the gate check counts the closer's own commit as new code. The late `.blt` test has no closer code commit.
- Reproduce: In a new Git repo in a temp dir, start the main closer with an accepted uncommitted patch and `Gates: still valid`. Commit that patch. Add one commit that changes only `.blt/test-registry.txt`. The diff and untracked parts stay the same across the registry commit. Run the original finish command: it lists both commits, says `must run again`, exits 2, and leaves HEAD and the issue unchanged. The same probe without the registry commit closes. The failure also happens after an earlier code move where `--gates-passed` saved a new pass.
- Expected: Finish closes without a new gate run for the registry move. An extra commit outside `.blt` still makes the gates due.

## Verified claims

- Round 03 D1: `tests/cli.rs:14887-14953` checks a late code commit, the commit list, unchanged HEAD and issue after refusal and a failed gate, a stale save refusal, and finish after a fresh pass. Mutants that skip the finish guard or the pending commit range check failed.
- `tests/cli.rs:14958-14975` checks a late registry move when the audited work was already committed. A mutant that includes `.blt` in the gate diff failed. The same claim after the closer commits the patch fails in `lead-2`.
- `tests/cli.rs:14858-14882,15229-15259` check a new code commit before and after the accepted commit and finish after a pass. The first test also checks that committing just the patch after the pass does not make the gates due. A temp repo probe confirmed the accepted commit alone needs no new pass, and that a registry move before saving a pending pass is allowed. No mutant for those probe checks.
- `tests/cli.rs:14751-14773,15046-15087` check the registry commit list and finish, the changed diff and untracked refusals, the rewritten HEAD refusal, and no `Change:` line on refusal. Mutants that ignore the diff and untracked parts or skip the first ancestor check failed.
- Round 01 D1: `tests/cli.rs:14801-14855,14980-15035` check the registry merge and its commit list, a merge that drops code, a code revert, and a reverted copy of the accepted patch. Mutants that count `.blt`, skip the end-to-end tree check, or skip the new commits when the trees match failed.
- Round 01 D2 and D3, round 02 D1, and the branch contract: `tests/cli.rs:14524-14745` check `.blt` and code moves, the saved base, the list from that base, a new tip on the same base, and a submodule entry change hidden by Git config. Mutants that count `.blt`, save the old base, skip the tip check, or let Git hide the submodule change failed. `tests/cli.rs:14801-14813` checks the main commit list label. `loop/roles/closer-branch.md:12-21` gives commands with no hashes to copy. No mutants for text.
- With `TMPDIR` unset, `cargo test --locked --quiet --test cli loop_closer_main` passed all 10 tests. `cargo test --locked --quiet --lib --test cli` and `cargo +1.89 test --locked --quiet` each passed 13 library tests and 302 CLI tests, including the B114 test. `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `sh -n loop/bin/loop`, and `git diff --check "$(git merge-base main HEAD)"` passed. These are gate checks, not mutant cases.
- All 11 mutants were caught. The probes for both findings ran only in new temp repos. Git status did not change in either checkout after the probes.

## Not verified

None.
