# Audit: B116, round 10 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD e801d386934dd53973c670ea1e064a3b7e2cc282
diff 93b80f650db5 untracked e69de29bb2d1`. I read the diff from
`git merge-base main HEAD` in `/config/workspace/Billet-b116`.
The probes and mutants ran in new directories under `tmp/`. After
the probes, `git status --short` showed only the original five
modified files in the issue worktree.

## Findings

### lead-1 (P1) The closer finishes a change that touches a gitlink

- Where: `loop/bin/loop:2547-2616,2667-2687`;
  `loop/roles/closer-branch.md:44-50`; `tests/cli.rs:15194-15232`.
- Problem: The person's decision in the B116 note of 2026-12-08
  20:19:08 UTC leaves gitlinks to B121. The plain `--finish` refuses
  as it does for any saved conflict fix, but its `Next:` gives
  `--finish-conflict`, which closes the issue and removes the branch
  and worktree. It does not hand the case to the person.
- Reproduce: In a test repo, accept a commit that changes `code.txt`
  and moves a named gitlink `module` to another commit. On main,
  change only `code.txt`. Run `close B1 --rebase`, save the yes with
  the printed key, keep both lines in `code.txt`, and continue the
  rebase. The only unmerged path was `code.txt`. Record a passing
  check and fast-forward main. Plain `--finish` gave
  `--finish-conflict` in `Next:`. `close B1 --finish-conflict
  --summary 'Probe done'` exited 0, wrote `conflict-fix.diff`,
  removed the worktree and branch, and closed B1. The named test at
  `tests/cli.rs:15194-15232` also passes when the gitlink itself is
  in conflict.
- Expected: If the conflict or change touches a gitlink, automatic
  finish refuses before it writes a report, removes anything, or
  closes the issue. `Next:` hands the case to the person. A text
  conflict and change without a gitlink still finish.

### lead-2 (P2) The gitlink report test does not prove the saved change includes the gitlink

- Where: `loop/bin/loop:1402-1405,2562-2564`;
  `tests/cli.rs:15210-15232`.
- Problem: The test proves that a setting change does not break
  finish and that the report has both gitlink commits. It passes
  even if the saved proof omits gitlinks each time. The report
  uses a separate patch command.
- Reproduce: In a copy, use `--ignore-submodules=all` only in
  `change_of`, then run `cargo test --locked --quiet --test cli
  loop_closer_conflict_gitlink_fix_is_in_committed_report`. The
  test still passes.
- Expected: When B121 adds automatic finish for gitlinks, a test
  fails if the proof always drops them. B116 needs a refusal test,
  not a stronger test for the finish that the person cut from scope.

## Verified claims

- Round 09 D1: `change_of` uses `--ignore-submodules=none
  --submodule=short` in both the proof save and check. The named
  gitlink test passes with both ignore settings set after the
  fast-forward. Removing both options in a copy failed at
  `tests/cli.rs:7703` with `the saved conflict approval of B1 no
  longer matches the accepted change of round 01.` The mutant
  that always hides gitlinks survived; see `lead-2`.
- Round 08 D1: `tests/cli.rs:15596-15631,15653-15736` checks that
  the first rebase and retry leave ignored bytes, refs, index and
  reflog intact when a gitlink is at risk. The main-only history
  test still reaches the conflict and saves the matching yes without
  changing local bytes. These tests did not change in round 10; no
  new mutant.
- Round 08 D2: `tests/cli.rs:15210-15232` checks both gitlink
  commits in the report on main, with no claim that the patches
  are the same. A mutant using `--submodule=log` in `conflict_patch`
  failed at `tests/cli.rs:15222`: the report did not have the
  required Git patch header. The positive finish case is out of
  B116 scope under the later decision.
- No yes: `tests/cli.rs:14927-14972` checks a restored branch and
  clean index, refusal at finish, and no saved approval or report.
  The wrong key and second stop tests also pass. These tests did
  not change in round 10; no new mutant.
- Yes and pass: `tests/cli.rs:14976-15135` checks that finish needs
  a pass and that the report is committed on main, the branch and
  worktree are gone, and the issue is closed. The text-only probe
  also finished, kept both changes, and wrote the report. No mutant
  for this probe.
- Failed or stale gate: `tests/cli.rs:15237-15299` runs a failed
  gate, leaves the pass blank, and checks that finish refuses.
  The save command for the old tip refuses after an amend. The
  refs, issue and report remain as before. The test did not change
  in round 10; no new mutant.
- `loop/roles/closer.md:16-33` and
  `loop/roles/closer-branch.md:30-49` require the person's yes
  before a fix, both sides where possible, and a stop on a failed
  gate. No mutant for role text.
- `sh -n loop/bin/loop`, `git diff --check` against the merge base,
  `cargo fmt --all -- --check`, and `cargo clippy --locked
  --all-targets --quiet -- -D warnings` passed. The focused
  `loop_closer_conflict_` run passed all 18 tests, including the
  three gitlink tests. `cargo test --locked --quiet --lib --test
  cli` and `cargo +1.89 test --locked --quiet` each passed 13
  library and 349 CLI tests.
- The role listed no `Contract notes:` IDs.

## Not verified

- A live closer session with a person. The tests and probes run
  the commands, not a live exchange at each stop.
