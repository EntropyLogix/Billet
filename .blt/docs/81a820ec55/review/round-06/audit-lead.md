# Audit: B135, round 06 (lead)

## Verdict

changes needed

## Code state

The linked worktree matches the handoff: HEAD
`71e631060d983e406afc7ffa989f42bf181fb969`, diff `aa83c6ac3332`,
untracked `e69de29bb2d1`. The merge base is HEAD.

## Findings

### lead-1 (P1) A base check can leave the comment on a new head

- Where: `loop/bin/loop:4355-4385,5771-5775`.
- Problem: `receive_recheck` reads the PR, then checks origin and
  reads the base from the remote. It checks the head from the old
  reply, then posts. The remote base read can take up to 120 seconds.
- Reproduce: In a local shell probe with the real comment and recheck
  functions, let the fork check and PR read see head A. Move the PR
  head to B during the remote base read, but return the same base.
  On `yes`, the comment stub is called while the live head is B.
- Expected: Do the remote base check before the last live PR read.
  Do not call the comment command if the head moved during that check.

### lead-2 (P1) Report cleanup can remove a local commit's reflog

- Where: `loop/bin/loop:5634-5652`.
- Problem: A clean, detached worktree at the old head can have local
  commits that only its HEAD reflog names. Cleanup removes that log.
- Reproduce: In a marked report worktree, make a local commit on
  detached HEAD, then switch back to the old report head without
  making a branch. Run `receive_prune_old_reports`. A local Git probe
  removed both the report and the worktree. `git fsck --unreachable`
  then listed the local commit.
- Expected: Clear the old reports and keep the worktree and its
  reflog when the log is needed to recover local commits. A worktree
  used only for the old reports can still be removed.

### lead-3 (P2) A mixed report can post only some of its findings

- Where: `loop/bin/loop:5709-5714,5752-5759`.
- Problem: Bad `Finding:` lines are dropped. A good line makes the
  check pass, even when another finding is lost from the comment.
- Reproduce: Give the lead one JSON finding for `src/check.rs:10`
  and `Finding: src/save.rs:20; erases the last value; keep it on error.`
  before `Verdict: changes needed`. In a local shell probe, both
  findings printed, but on `yes` the comment stub got only one note.
- Expected: Do not offer or post a partial comment. If a finding
  cannot be read, name the problem and keep the full report and path
  so a person can review it.

### lead-4 (P2) Cleanup leaves a copy of old Codex findings

- Where: `loop/bin/loop:5347,5373,5400-5404,5650-5652`.
- Problem: Codex writes `audit-lead.*/last-message.txt` beside the
  report worktree. That copy stays after the next run clears
  the named report and removes the worktree.
- Reproduce: Use a local Codex stub that writes a finding and verdict
  to `--output-last-message`. Save the lead report and run
  `receive_prune_old_reports` for the same PR. The named report and
  worktree are gone, but `last-message.txt` still has the finding.
- Expected: Do not leave a second copy of the report after its
  expiry. Keep other local files and worktrees.

## Verified claims

- Round 05 D1: The paused rebase can continue with `local.txt` after
  both old reports are gone (`tests/cli.rs:31625-31655`). The mutant
  that skips the Git operation check fails at line 31653.
- Round 05 D2: Empty, missing, or bad findings alone give no preview
  or post and leave a report path (`tests/cli.rs:29182-29206`).
  A mutant that turns a number field into text fails at line 29193.
  Mixed reports still have `lead-3`.
- Round 05 D3: Real `blt` takes short and long notes with the place,
  problem, and result, including the queue example and the cases
  with semicolons (`tests/cli.rs:31414-31489`). Keeping only the end
  of the result fails at line 31481.
- The preview follows the findings. The commands stay in order.
  No input or `no` posts nothing and `yes` posts once
  (`tests/cli.rs:31259-31387`). Posting without `yes` fails at
  line 31264; keeping one note instead of six fails at line 31288.
- A head change during the fork check stops the post. Skipping the
  last recheck fails at `tests/cli.rs:31503`. This does not cover
  a move during the remote base check (`lead-1`).
- After sync, the printed commands write to B3, not the new B2.
  They also work when the issue is open
  (`tests/cli.rs:31008-31032,31065-31090`). Using B2 instead of the
  key fails at line 31015. The open case needs no second key mutant;
  the test uses real `blt` and checks notes and status.
- The workflow case shows the preview in normal mode and does not
  post in audit-only mode. It does not push, approve CI, or merge
  (`tests/cli.rs:31110-31188`). No added mutant for the old stop on
  taking workflow changes. A PR with no issue key gets findings
  without issue commands (`tests/cli.rs:31576-31590`).
- One `Reports:` path is printed, even with only an extra report.
  A rerun for the same PR clears its named reports even if closed;
  other PR reports, drafts, manual reports, and unmarked worktrees
  stay (`tests/cli.rs:29169-29206,31385-31412,31505-31569`).
  Local cleanup probes cover the gaps in `lead-2` and `lead-4`.
- No `Contract notes:` IDs in `blt show B135`. The contributor
  guide and loop readme agree on the fork steps. These text checks
  need no mutant.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check`, and
  `cargo clippy --locked --all-targets --quiet -- -D warnings`
  passed. `cargo test --locked --quiet --test cli loop_receive_`
  passed 28 tests; `cargo +1.89 test --locked --quiet` passed
  13 lib and 354 CLI tests. All seven mutants failed on the named
  assertions. The linked worktree status was the same after probes.

## Not verified

- No live GitHub comment was sent. The final PR read and comment
  call are separate; even a later read cannot prove the head is
  still the same when GitHub takes the comment.
