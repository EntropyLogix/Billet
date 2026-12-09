# Audit: B116, round 04 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: `HEAD e801d386934dd53973c670ea1e064a3b7e2cc282 diff e7d35f8355f8 untracked e69de29bb2d1`. `git status --short` showed the same five changed files after the probes. There are no contract notes to check.

## Findings

### lead-1 (P1) A refused retry can leave the branch rebased

- Where: `loop/bin/loop:2248-2251`, `tests/cli.rs:15441`.
- Problem: The retry checks for the saved conflict only if Git stops. If Git resolves the conflict by itself and finishes, the command refuses but leaves the new commit and file on the issue branch. The person's yes was for a fix at the conflict shown, not for this result.
- Reproduce: In a new Git repo with the accepted work on a linked branch, change `code.txt` from `a` to `b` on that branch and from `a` to `main side` on `main`. Run `blt-loop close B1 --rebase` and save its conflict key. Before the retry, run `git config merge.default union`; leave both tips still. Run `blt-loop close B1 --approve-conflict KEY`. In the probe Git said `Successfully rebased and updated refs/heads/b1`, then the tool refused with exit 2. The branch tip changed and `code.txt` held both `main side` and `b`. Main did not move and no approval file was saved.
- Expected: If the retry does not stop at the same conflict on the same target, leave the branch tip, index and files as before the retry. Save no yes and do not run the gates or finish.

## Verified claims

- No yes: `tests/cli.rs:14914-14958` checks the restored tip, clean state, no approval or report, and refusal to finish. The test caught a mutant that did not abort.
- Yes and finish: `tests/cli.rs:14963-15112` checks the pass, refusal before merge, both sides in `main`, the saved patch delta, retry, clean-up and close. The test caught a mutant that left out the delta. A scratch probe kept only the main side with a yes: the empty rebased range still needed a gate pass, and finish wrote the patch delta and closed the issue.
- Failed gate: `tests/cli.rs:15117-15179` checks refusal with no saved pass and refusal to save a pass for a moved tip. The test caught a mutant that let finish go on without a pass.
- Round 01 D1: `tests/cli.rs:15184-15234` checks that a side merge does not count. The test caught a mutant that checked all ancestors instead of first parents.
- Round 01 D2 and round 02 D2: `tests/cli.rs:15239-15335` checks two stops with cached fixes, unmerged files, refusal to check gates during the rebase and both fixes in `main`. The test caught a mutant that let the first rebase use rerere. `loop/roles/closer-branch.md:30-49` tells the closer to wait before each fix not covered by a yes. That instruction needs no code mutant.
- Round 02 D1: `tests/cli.rs:15340-15436` checks that an abort ends the yes and that a new yes works. The abort test caught a mutant that did not check the approved rebase.
- Round 03 D1: `tests/cli.rs:15441-15509` checks a moved target, a wrong stop on the current target, and success with the new key. The test caught mutants that dropped either guard. It does not cover a retry that ends without a conflict; see `lead-1`.
- Gates: `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`, and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed. `cargo test --locked --quiet --test cli loop_closer` passed 71 tests. Both `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet` passed 13 unit and 339 CLI tests.

## Not verified

No live closer session with a person's reply was run. The tests and probes call the commands that save the yes and the gate pass. A live session would check that the closer waits for the person's yes before each fix and stops at a failed gate.
