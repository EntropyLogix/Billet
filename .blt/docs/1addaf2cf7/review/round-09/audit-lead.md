# Audit: B116, round 09 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD 41f8118deda4df3b96e73f3a26732f8e8504c777
diff 993dafc3b6f6 untracked e69de29bb2d1`. I read the diff from
`git merge-base main HEAD` in `/config/workspace/Billet-b116`. The
probes ran in new local test repositories. `git status --short`
showed no change to the worktree after the probes.

## Findings

### lead-1 (P1) A submodule diff setting can block an approved finish

- Where: `loop/bin/loop:1402-1404,2561-2563`. The report uses
  a different Git command at `loop/bin/loop:2496-2498`.
- Problem: `change_of` lets `git diff-tree` hide a gitlink when
  `submodule.<name>.ignore=all`. The same accepted commit range
  then gives a different hash. `--finish-conflict` refuses before
  it can write the report or close the issue.
- Reproduce: Track a gitlink `module` with an entry in `.gitmodules`.
  Accept an issue that changes the gitlink and a text file. Make main
  change the same text file. Show the conflict, save the yes, keep
  both text changes, save the gate pass, and fast-forward main.
  Run `git config submodule.module.ignore all` in main and then
  `blt-loop close B1 --finish-conflict --summary done` in the test
  repository. The command says the saved approval no longer matches
  the accepted change. Main and the issue branch still have the
  same passed tip. There is no `conflict-fix.diff`. The same command
  finishes and writes the report after `git config --unset
  submodule.module.ignore`, with no change to any commit.
- Expected: A submodule diff setting cannot change the proof for
  the same code or hide a changed gitlink from the proof. The
  approved, tested and merged fix finishes and records the full
  patch difference.

## Verified claims

- Round 08 D1: `tests/cli.rs:15589-15624,15646-15688` checks that
  checkout and replay gitlinks are seen with `diff.ignoreSubmodules=all`.
  Both commands refuse and keep the bytes, refs, index and reflog.
  In a copy, a mutant skipped the checkout path check but kept the
  replay check. The checkout test failed at `tests/cli.rs:7726`:
  rebase reached the conflict instead of refusing first. A separate
  probe used a gitlink with a tab in its name and an ignored file at
  that path. The first rebase named the path and left the bytes,
  refs, index and reflog the same.
- The main-only history case in D1 passed at `tests/cli.rs:15692-15729`.
  The first rebase stopped at the text conflict, and the retry saved
  the yes. Both kept the ignored bytes. This is the unchanged test
  from round 08, so I did not make another mutant for it.
- Round 08 D2: `tests/cli.rs:15139-15226` checks the issue and
  resolved gitlink commits in the report from main with
  `diff.ignoreSubmodules=all`. It passed. A mutant used
  `--submodule=log` in the patch command instead of `short`.
  The test failed at `tests/cli.rs:15215`: the report did not
  contain the expected gitlink patch. The probe for `lead-1` checks
  a different setting and finds a failure before report generation.
- No yes or wrong key: `tests/cli.rs:14927-14972,15886-15955` and
  the test repo probe show the branch restored, no saved yes, and no
  report. The probe also changed only the key digest and saw the
  retry abort at the same target. I used the probe for this point.
- Yes, gates and finish: `tests/cli.rs:14976-15135` checks that
  the pass is required, the tip is on main, the report is in Git,
  and the branch, worktree and issue are finished. In the probe for
  `lead-1` the same approved and passed tip also finished with the
  setting off. I used that probe for this point.
- Failed or stale gate: `tests/cli.rs:15230-15292` checks that the
  failed gate leaves no pass and that a check for an old tip cannot
  save one. A mutant removed the pass check in `conflict_checks`.
  The test failed at `tests/cli.rs:7726`: finish got as far as the
  merge check without a pass.
- The full run also passed the tests for a merge on the side of
  main (`tests/cli.rs:15297-15348`), two stops with rerere enabled
  (`tests/cli.rs:15352-15448`), an abort, a fresh yes and a retry
  with no conflict (`tests/cli.rs:15453-15586`). These tests did
  not change in round 09. `loop/roles/closer-branch.md:30-49`
  says to keep both sides when possible, stop before a fix that
  needs a new yes, and stop after a failed gate. No mutant for text.
- `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check` and
  `cargo clippy --locked --all-targets --quiet -- -D warnings`
  passed. The three named gitlink tests passed.
  `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and
  349 CLI tests, with all 18 conflict tests.
- The role listed no contract note IDs. The handoff has no
  contract notes to check.

## Not verified

- A live closer session with a person. The tests and probes run the
  commands. A live session would show whether the closer asks and
  waits at each stop not covered by the person's yes.
