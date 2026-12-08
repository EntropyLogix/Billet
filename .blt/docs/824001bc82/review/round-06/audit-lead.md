# Audit: B134, round 06 (lead)

## Verdict

changes needed

## Code state

The worktree matched the handoff: HEAD `af03984758576b0a87bb9485471e83d6d47db9d2`,
diff `e6b57b95ee7b`, untracked `e69de29bb2d1`. The diff from the common
base changes `loop/bin/loop`, `tests/cli.rs`, and `loop/README.md`.
After the probes and mutants, `git status --short` still listed only
those three files in the worktree.

## Findings

### lead-1 (P1) Receive can overwrite a draft in a nested Git checkout

- Where: `loop/bin/loop:4122-4123`, `4146-4157`, `6179-6183`, and
  `6334-6335`.
- Problem: Git reports a new nested checkout as one path, ending in
  `/`. The overlap check adds another `/`, so it misses a file below
  that path. Git can overwrite a file that the outer repo ignores.
- Reproduce: Put a nested Git repo at `.blt/docs/<other-key>/nested/`.
  Commit `local.md` there, then give it new, uncommitted text. Ignore
  `local.md` in the outer repo's `.git/info/exclude`; outer Git status
  shows `?? .blt/docs/<other-key>/nested/`. Add `local.md` at that path
  to `origin/main` and receive a PR for a different issue. The probe
  did this with the nested repo present at the start and with it made
  by mock `gh pr merge`. Both times `receive` exited 0, moved both
  tips, and replaced `local draft` with `upstream draft`. Without the
  ignore rule, no bytes changed, but the early case still merged the
  PR and only Git stopped the local update. A direct `jq` check
  returned no overlap with the final `/`, and overlap without it.
- Expected: Count the nested checkout path as covering its files.
  If it is already there, stop before GitHub merges. If it appears
  during the merge, leave local `main` and the draft alone, keep
  `Verdict: merged`, and give a `Next:` line.

## Verified claims

- Round 05 D1: `tests/cli.rs:28753-28851` checks both tips and the
  local bytes in all three cases, and the late `Next:` line. Three
  mutants failed: taking issue keys from both lists stopped the
  disjoint case; dropping the upstream paths from the early or
  late check let that step miss the conflict.
- Round 05 D2 and D3: `tests/cli.rs:29112-29264` checks the last pick
  and the revert without a head ref, the staged blob, operation
  state, tips, verdict, and `Next:`. Mutants that missed a single
  sequencer line or skipped a sequencer revert failed. Removing the
  check just before `gh pr merge` failed at `tests/cli.rs:29228`:
  the mock merge was called when the pick began during CI.
- Other issue work: `tests/cli.rs:28663-28749` checks the linked
  session, staged claim, unstaged note, and new document. A mutant
  that blocked the linked session failed. A probe also kept a
  staged close and a new document with a space and newline in its
  name; both tips moved and the local status and bytes stayed.
- PR issue and path: `tests/cli.rs:28858-28950` checks early refusal
  and the late stop with only the remote tip changed. Removing the
  issue key check let a new document for the PR issue pass;
  removing the final local check left Git to stop for the late
  edit. Both mutants failed their tests.
- Other stops: the existing outside-path test at `tests/cli.rs:28559`
  passed, with no mutant because the test did not change. The tests
  for a pending merge, cherry-pick, revert and `git am`, orphan
  documents, and bad new issue files also passed. No new mutants
  for the unchanged tests from past rounds.
- Gates: `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check`, and
  `cargo clippy --locked --all-targets --quiet -- -D warnings`
  passed. `cargo test --locked --quiet --test cli loop_receive_`
  passed all 34 tests. `cargo test --locked --quiet` and
  `cargo +1.89 test --locked --quiet` each passed all 369 tests.
  The format gate did not write files. No mutants for gates or text.

`blt show B134` lists no contract note IDs. The handoff lists none.

## Not verified

No live GitHub merge ran. The tests and probes used mock `gh` and
local Git repos.
