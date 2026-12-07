# Audit: B112, round 07 (lead)

## Verdict

changes needed

## Code state

The code matches the handoff: `HEAD ef57d5ea02bb6e67c23f8224878a974d43387122 diff d1c4a0710264 untracked e69de29bb2d1`.
I read the six changed files against `git merge-base main HEAD`. There
are no untracked files or contract note IDs.

## Findings

### lead-1 (P1) A new check can take the pass from an old gate run

- Where: `loop/bin/loop:1851-1854,1912-1933,1998-2025`.
- Problem: A new check replaces the pending state for the issue and
  round. The save command from the first check reads that new state.
  It can mark files or a branch base as checked even though the gates
  never passed on them.
- Reproduce: In a test repo in main mode, make a code commit after
  the handoff so `close ID` asks for gates. Run a gate that accepts
  LF but not CRLF in a tracked file in a nested submodule with
  `text eol=lf` and `diff.ignoreSubmodules=all`. Pass on LF, then
  change the file to CRLF. The Git blob and outer fingerprint stay
  the same. Run `close ID` again without a new pass. The first
  `--gates-passed` command exits 0 with `Gates: saved`. Then `--finish`
  exits 0 and closes the issue while the gate still fails.
- Reproduce in branch mode: Rebase onto a base with `good` in a
  tracked gate input. Run `--check-base` and pass the gate. Commit
  `bad` on main and rebase again. Run `--check-base` again without
  a new pass. The old save command exits 0 and the next base check
  says `Gates: still valid`, though the gate fails on this base. In
  both modes the old save command refuses if there is no second check.
- Expected: The save from the first check refuses after a second
  check for different inputs. No new pass is saved until the gates
  pass for the inputs of the second check.

## Verified claims

- Round 06 D1: `tests/cli.rs:15029-15156` checks both refusals, both
  indexes, HEAD, review status and a fresh pass. A probe with two
  levels of submodules also got both refusals and unchanged indexes
  and HEAD without a second check. The mutant that keeps the file
  names but drops their raw bytes in submodules failed the test.
- Main tree gate inputs: `tests/cli.rs:14958-15024,15161-15211`
  checks late edits, raw bytes hidden by a clean rule, a fresh pass,
  staged files left out of the close commit and reuse after the
  accepted patch. Mutants that drop the raw main file bytes or the
  saved state comparison both failed.
- Main moves: `tests/cli.rs:14751-14953,15214-15259` checks registry
  moves and merges, code moves and merges, a failed gate, late
  commits and a code change that was undone. Mutants that count
  registry files, miss code changes, skip per-commit checks or let
  finish ignore a due gate all failed. The tests check the printed
  commits and gate commands as text; no mutant for the text.
- Refusals: `tests/cli.rs:15302-15349` checks a changed diff, changed
  untracked files and a diverged HEAD. Removing each check in turn
  made its test fail.
- Branch base: `tests/cli.rs:14513-14747` checks code and registry
  moves, the saved base, gitlinks and a stale tip.
  `loop/roles/closer-branch.md:12-21` gives commands with no hash to
  copy. Mutants that count registry files, keep the old base, ignore
  gitlinks or accept a stale pending tip all failed.
- The diff leaves `accepted_on_main` in place. The round 06 decision
  to leave the later-revert check out of scope still holds. No
  mutant for that rejected point.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check "$(git merge-base main HEAD)"`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
  `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library tests and
  306 CLI tests with the default `TMPDIR`. The format check was read
  only. Mutants and probes ran in fresh copies or test repos. The
  issue worktree still has the same six changed paths.

## Not verified

None.
