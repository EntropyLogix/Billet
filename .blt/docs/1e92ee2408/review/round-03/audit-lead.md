# Audit: B112, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff. Audited the diff from `git merge-base HEAD main`, with no extra files in the worktree.

## Findings

### lead-1 (P1) Main can close after its gate result goes stale

- Where: `loop/bin/loop:1553-1558,1970-1978`; `loop/roles/closer-main.md:3-6,15`.
- Problem: The closer can follow the printed steps and close without gates for the new code. `--finish` checks the new HEAD but does not act on `Gates: run again`.
- Reproduce: In a scratch Git repo, commit the audited work in the main checkout before the handoff. Accept the round and start `blt-loop close ID`. It says `Gates: still valid` and starts at step 2. Commit `later.txt` on `main`. The diff and untracked parts still match the handoff. A fresh `blt-loop close ID` names the commit and says `Gates: run again`. The printed `blt-loop close ID --finish --summary TEXT` still exits 0 and closes the issue with no gate run. The probe gate `test ! -e later.txt` fails on this HEAD.
- Expected: Do not close on the stale gate result. Name the new commit and require the gates on the new code. Leave the issue in review if a gate fails. A move that changes only `.blt` must not cause a new gate run.

## Verified claims

- All README gates pass with `TMPDIR` unset: `cargo fmt --all -- --check`, `cargo clippy --locked --quiet --all-targets -- -D warnings`, `cargo test --locked --quiet --lib --test cli`, and `cargo +1.89 test --locked --quiet`. Both test runs pass 13 library and 300 CLI tests, including the B114 case. `sh -n loop/bin/loop` and `git diff --check "$(git merge-base HEAD main)"` pass.
- Round 02 D1: The exact test at `tests/cli.rs:14634-14668` passes. A mutant that skips only new submodule entries fails at line 14667. The first code move still asks for gates.
- Branch gate choice and saved base: `tests/cli.rs:14518-14629` checks a code move, a `.blt` move, and a new check after gates are saved. Mutants that count `.blt` or keep the old gate base fail. Line 14576 checks the commit list from the gate base (round 01 D3). The rule at `loop/roles/closer-branch.md:12-18` gives commands, not hashes to copy.
- Round 01 D2: `tests/cli.rs:14719-14732` checks that a new tip on the same base cannot save gates. A mutant that checks only the base fails at line 14728.
- Main gate choice and commit names: `tests/cli.rs:14750-14770,14857-14941` checks a registry-only move, a code move, and a move with a revert. Counting `.blt` or skipping the new commits' diffs from their first parents makes a test fail. The role text tells the closer to stop if a gate fails; the scratch probe checks the gap at finish.
- Round 01 D1 and D3: `tests/cli.rs:14800-14853` checks both commits in a registry merge, the `Commits since the handoff:` label, and a merge that drops code. A mutant that skips the old-to-new tree check fails on the merge that drops code.
- Main refusal: `tests/cli.rs:14946-14988` checks a changed diff, changed untracked files, and a HEAD outside the handoff history. Dropping either fingerprint part lets a refused case go on. Skipping the first ancestry check gives the wrong refusal after writing the accepted change.
- The ten mutants above ran only their target tests in scratch copies. No mutants for command text or commit list labels. No mutant for the finish gap: the scratch probe shows it in the unmodified code. `git status` shows no worktree changes from the probes.
- The issue has no `Contract notes:` IDs. The handoff records none.

## Not verified

None.
