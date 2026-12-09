# Audit: B135, round 03 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `934482a0e5b0f982bd1813bd0dfad208e6a7fe4e`,
diff `bbd1e12c38a4`, untracked `e69de29bb2d1`.

## Findings

### lead-1 (P2) A long finding loses the expected result

- Where: `loop/bin/loop:5645-5652`, `tests/cli.rs:31322-31333`.
- Problem: Cutting the note at 500 characters can cut off what the author
  must change. The test checks for `...`, not for the expected result.
- Reproduce: In a clean test directory, feed the comment helper a
  `Finding: src/reader.rs:10:` line with more than 500 characters before
  `; Reject the value before writing.` and a second short finding. Run
  both printed `blt note` commands. Both pass, but `blt show` has no
  `Reject the value before writing.` in the long note.
- Expected: Each note fits the limit and tells the author where the
  problem is, what is wrong, and what result is needed.

### lead-2 (P2) An empty finding turns into an owner note

- Where: `loop/bin/loop:5649-5657,5699-5719`.
- Problem: The first pass drops an empty `Finding:` line. The last
  pass takes that same line as plain text, so the empty report check
  does not stop the comment.
- Reproduce: In a test directory, give `receive_changes_needed` a
  lead report with `Finding: `, a blank line, and
  `Verdict: changes needed`. Let the head checks pass and type `yes`.
  The local `gh` stub gets a comment with `blt note ... --by owner 'Finding:'`.
- Expected: With no finding, show the problem and the report path.
  Do not ask to post or call `gh pr comment`.

### lead-3 (P2) Kept reports can have no printed path

- Where: `loop/bin/loop:5476-5484,5751-5782,6293-6305`.
- Problem: `receive` keeps a report as soon as a write passes, but
  prints `Reports:` only after the lead gives a valid verdict.
- Reproduce: In a test directory, run `receive_run_audits` with a stub
  extra auditor that replies `No findings.` and a lead that replies
  `No verdict here.`. It writes `audit-2.md`, then refuses without a
  `Reports:` line. Cleanup keeps the worktree because the write set
  `RECEIVE_REPORTS`.
- Expected: If the run keeps reports, it prints their path, even when
  it stops before it has a lead verdict.

### lead-4 (P3) The contributor guide still says to reopen an open issue

- Where: `CONTRIBUTING.md:44-51`.
- Problem: The guide gives the old steps, not the commands from the
  comment. It tells the author to reopen even when the issue is open.
- Reproduce: Run step 2 in a local registry with an open `B1`. It fails
  with `blt: issue B1 is already open`.
- Expected: The guide and `loop/README.md` give the same steps, with
  reopen only for a closed issue.

## Verified claims

- Round 02 D1: `tests/cli.rs:31353-31396` checks that a closed PR loses
  its old report and does not touch an unmarked detached worktree or
  PR 8. The test fails on `keep.txt` without the marker checks.
- Round 02 D2: `tests/cli.rs:31015-31041` runs the commands for an open
  issue and checks one owner note per finding. The test fails when
  the command always reopens.
- `tests/cli.rs:30959-30984` checks that after sync the commands reopen
  and add notes to B3, leave upstream B2 alone, and use the same key
  for `work` and `contribute`. The test fails when the comment uses the
  old number instead of the key.
- `tests/cli.rs:31170-31218,31251-31298,31314-31351` checks the order,
  count, shell quoting, note limit, and consent. The tests catch a
  dropped note, a post with no answer, and a missing new head check.
  They also check that `no` posts nothing and `yes` posts once.
- `tests/cli.rs:31220-31249,31299-31312,31353-31396` checks that report
  paths stay until the next run for the same PR. The D1 mutant covers
  the risk to unrelated worktrees. The bad verdict path was probed
  instead (lead-3).
- `tests/cli.rs:31046-31136` checks the workflow stop, comment after
  `yes`, and no post with no answer, a moved head, or audit-only. It
  checks no push, CI approval, or merge. The test fails if the workflow
  branch skips the comment when changes are needed.
- The short and long note text, empty finding, and guide were checked
  by local probes, not mutants. There were no `Contract notes:` IDs
  to check.
- `cargo test --locked --test cli loop_receive_changes --quiet` passed
  (3 tests). The workflow and old renumber tests passed on their own.
  `cargo fmt --all -- --check`, `sh -n loop/bin/loop`, `git diff --check`,
  and `cargo clippy --locked --all-targets --quiet -- -D warnings`
  passed. `cargo test --locked --lib --test cli --quiet` and
  `cargo +1.89 test --locked --quiet` each passed 13 lib and 353 CLI tests.

## Not verified

No live GitHub comment was posted. Comment tests used a local `gh` stub.
