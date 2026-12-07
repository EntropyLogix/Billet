# Audit: B112, round 06 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ef57d5ea02bb6e67c23f8224878a974d43387122`,
diff `2d4adec99e78`, untracked `e69de29bb2d1`.

## Findings

### lead-1 (P1) Main mode misses gate inputs in a submodule

- Where: `loop/bin/loop:1566-1576`, used by the save at `:1889-1897`
  and the finish check at `:1594-1597,2085-2089`.
- Problem: The tree gives only the submodule path and its commit ID.
  The file check skips that path because it is a directory. A gate can
  read a tracked file there, but the saved state does not use its bytes.
- Reproduce: In a temp repo, add a local submodule at `deps/lib`. In
  the submodule, track `input.txt` with `text eol=lf` and write
  `good` with LF. Use a gate that compares the bytes with
  `printf 'good\n'`. Accept a main-mode handoff with the code already
  committed. Commit another code file in the main checkout and run
  `close ID`; it says `Gates: run again`. Run the gate with LF, then
  write the same text with CRLF. The gate fails and the Git blob and
  submodule commit stay the same, but `--gates-passed` exits 0 with
  `Gates: saved`. In a fresh check, save a pass with LF, then write
  CRLF before `--finish`. Finish exits 0, closes the issue and
  moves HEAD. The probe got both results with and without
  `diff.ignoreSubmodules=all`; with it, the outer fingerprint also
  stayed the same.
- Expected: Both commands refuse if the checked bytes in this tracked
  input changed. HEAD stays the same and the issue stays in review.
  A new pass on the current files lets finish close.

## Verified claims

- Round 05 D1 works for files in the main Git tree. In `tests/cli.rs:15023`,
  LF passes, CRLF fails with no Git diff, both stale commands refuse,
  and a new pass lets finish close. Three mutants were caught: drop the
  raw bytes, skip the pending state check, and skip the saved state
  check. My probe also got both refusals for a tracked path with a
  newline in its name. The submodule case is `lead-1`.
- Main mode: `tests/cli.rs:14751,14801,14824,14858,14887,15103,15156,15178,15205`
  check the commit list, registry-only moves and merges, new code and
  code changed back, a failed gate, late commits, and the accepted
  commit with and without a saved pass. The registry test caught a
  forced gate run; the new-code test caught a skipped history check.
  The other tests check paths through the same history check and the
  printed text; no separate mutant. The late-file test at `:14958`
  checks the real index and worktree after close. The state mutants
  above cover the late check; the index check covers work kept out of
  the commit.
- Main mode: `tests/cli.rs:15244,15273` check refusal and no `Change:`
  line for a changed diff, changed untracked files, and a diverged
  HEAD. Mutants that skip the fingerprint suffix or ancestry checks
  were caught.
- Branch mode: `tests/cli.rs:14524,14635,14673` check registry and code
  moves, the commit list, the saved base, a gitlink move hidden by
  Git config, and refusal for a stale pending tip. Mutants that force
  the base diff to match, keep the old base, or honor the Git ignore
  setting were caught. The commands in `loop/roles/closer-branch.md:12-21`
  use no hash from the closer. No mutant for role text.
- Round 05 did not ask for a change to how the closer finds the accepted
  code after a revert on `main`. The diff from main does not change
  `accepted_on_main`. No contract notes were listed.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check "$(git merge-base main HEAD)"`, and
  `cargo clippy --locked --quiet --all-targets -- -D warnings` passed.
  `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and
  305 CLI tests with the default `TMPDIR`. All ten mutants failed
  their target tests in a temp copy. No mutant for the gates.

## Not verified

None.
