# Audit: B116, round 08 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD e801d386934dd53973c670ea1e064a3b7e2cc282
diff 6ccec22f103f untracked e69de29bb2d1`. Worktree status did not
change after the tests or probes.

## Findings

### lead-1 (P1) Git diff settings can hide a path the rebase will replace

- Where: `loop/bin/loop:2198-2210,2328-2343`.
- Problem: `diff.ignoreSubmodules=all` hides gitlinks from the path
  check but does not stop Git from writing them. The first rebase
  can lose local bytes before asking for yes. The retry can lose
  the same bytes while saving approval.
- Reproduce: In a linked issue worktree, make `code.txt` conflict.
  Let main add a gitlink at `local.cache`, for example with
  `git update-index --add --cacheinfo 160000,COMMIT,local.cache`.
  Set `git config diff.ignoreSubmodules all` and ignore
  `/local.cache` in `.git/info/exclude`. Get the key before writing
  the ignored file. Write the file and run `close ID --rebase`:
  it prints the key, aborts, and the file is gone. Write the file
  again and run `close ID --approve-conflict KEY`: it saves
  approval and Git has replaced the file with a directory.
  In the probe, removing the Git setting made the first command
  name `local.cache` and keep its bytes.
- Expected: Both commands name the path and stop before rebase.
  They keep the ignored bytes and save no approval or report.

### lead-2 (P2) The conflict report can omit the merged gitlink fix

- Where: `loop/bin/loop:2495-2497,2517-2531`.
- Problem: The report also follows `diff.ignoreSubmodules=all`.
  It can say the accepted and merged patches are the same even
  when the fix changes a gitlink. This breaks the contract for
  the record of what was merged.
- Reproduce: In a linked worktree, change a gitlink named `module`
  on both sides to different commits. Approve the conflict and fix
  it with a fourth commit at `module`. Finish the rebase, save a
  gate pass and merge with `--ff-only`. Set
  `git config diff.ignoreSubmodules all` before `--finish-conflict`.
  In the probe, finish closed the issue and committed a report that
  said `The accepted patch and the merged patch are the same.`
  `git diff --ignore-submodules=none HEAD~2 HEAD~1 -- module`
  showed the change from the target gitlink to the merged gitlink.
- Expected: `conflict-fix.diff` shows the difference between the
  accepted and merged gitlink changes even with this setting.

## Verified claims

- Round 07 D1: `tests/cli.rs:15542-15600` checks both commands
  for a path only in main history and a path changed in replay.
  A separate probe of the path check allowed the main history
  case, where Git kept the local bytes through a stop and abort,
  and refused the issue history case. A mutant that skipped
  direct replay paths failed the replay test.
- For normal files, `tests/cli.rs:15485-15538,15605-15731`
  checks target checkout, a move to a directory or the root, and
  an unrelated deletion. A mutant with no checkout path list
  failed the first rebase test. The gitlink probe in `lead-1`
  found a gap in both commands.
- `tests/cli.rs:14914-15121` checks a stop with no yes, then a
  separate run with yes, a pass, a fast-forward, a committed
  report, worktree and branch removal, and closure. The gitlink
  probe in `lead-2` found a gap in the report. The report case
  was checked by a probe, not a mutant.
- `tests/cli.rs:15126-15188` checks that a failed gate leaves
  no pass and that an old check cannot save a pass for a new tip.
  A mutant that did not require the saved pass failed this test.
- `tests/cli.rs:15193-15345` checks refusal for a side merge and
  two stops despite cached fixes. `loop/roles/closer-branch.md:30-49`
  says to wait for yes before each fix not covered by an earlier
  yes, and to stop on a failed gate. The current round did not
  change those tests or this role text.
- `tests/cli.rs:15349-15481,15736-15804` checks that abort ends
  approval, a new yes can finish, a retry with no stop restores
  the branch and files, and a moved target or different stop
  needs a matching key and a new yes. These tests did not change
  this round.
- `sh -n loop/bin/loop`, `git diff --check`,
  `cargo fmt --all -- --check`, and
  `cargo clippy --locked --all-targets --quiet -- -D warnings`
  passed. `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library
  and 346 CLI tests, including all 15 conflict tests.
- `Contract notes` is `None`. No contract note ID was listed.

## Not verified

- No live closer session with a person was run. The tests and
  probes run the commands; the role text gives the steps.
