# Audit: B135, round 05 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `934482a0e5b0f982bd1813bd0dfad208e6a7fe4e`,
diff `26c601d7abd1`, untracked `e69de29bb2d1`. The probes left
the worktree unchanged.

## Findings

### lead-1 (P1) Old report cleanup removes a paused rebase

- Where: `loop/bin/loop:5634-5647,6348-6350`.
- Problem: A paused rebase can have the old detached head and a clean
  file status. Cleanup removes the worktree and the Git state that
  holds the local commit and lets the person continue the rebase.
- Reproduce: In a temporary Git repo, make a detached PR 7 worktree at
  commit A. Add a saved report and a valid `report-owner` entry for A.
  Make a local commit B in that worktree. Run `git rebase -i A` with
  `break` as the first step. HEAD is A, `rebase-merge/orig-head` is B,
  and status shows only the report. Run `receive_prune_old_reports`
  for PR 7. Both the worktree and its rebase state go away. No ref in
  the probe contains B after cleanup.
- Expected: Clear the old report, but keep the worktree and its Git
  state so the person can continue the rebase.

### lead-2 (P2) The comment can offer a note that is not a finding

- Where: `loop/bin/loop:5708-5715,5753-5765`.
- Problem: With no `Finding:` line, the parser treats other text as
  findings. It can ask the author to reopen an issue for `No findings.`
- Reproduce: Run `receive_changes_needed` for an issue with lead output
  `No findings.` and `Verdict: changes needed` on separate lines. With a
  local GitHub stub and `yes`, the preview shows a `blt note` command
  with `No findings.` and the comment stub runs.
- Expected: With no findings, print the refusal and report path. Do not
  print a comment preview, ask for consent, or post.

### lead-3 (P2) A long note can lose the main result

- Where: `loop/bin/loop:5693-5705`.
- Problem: The last semicolon is taken as the start of the result.
  When the result has two parts, cutting the middle can drop the
  first part and keep only the last.
- Reproduce: Give `receive_extract_findings` one line starting with
  `Finding: src/queue.rs:40: accepts a stale token.` Add
  ` The client sees success.` 12 times, then
  `; Return HTTP 409 for a stale token.`, then
  ` The audit log keeps a record.` 12 times, then
  `; keep the audit log.` The one note has 500 characters and keeps
  the place, problem and last part, but not `Return HTTP 409 for a stale token.`
- Expected: One note fits the limit and keeps the place, problem and
  main result, even with a semicolon in the result.

## Verified claims

- Round 04 D1: `loop_receive_changes_needed_comment_and_reports`
  posts once on `yes` with the same head and stops when the head moves
  during the fork check (`tests/cli.rs:31297-31310,31438-31447`).
  Removing the last head check made the moved-head test fail.
- Round 04 D2: The same test removes a report-only worktree, keeps
  another PR and an unmarked worktree, and removes old reports for a
  closed PR without deleting a draft or a manual report
  (`tests/cli.rs:31345-31369,31448-31515`). It failed when cleanup
  ignored the `assume-unchanged` flag. The Git probe found `lead-1`.
- Round 04 D3: The same test runs real `blt`. Short notes and the long
  note with one semicolon pass. It keeps the place, problem and result
  in both added semicolon cases (`tests/cli.rs:31371-31432`). The test
  failed when only the start of the problem was kept. The parser probe
  found `lead-3`.
- The comment preview follows the findings and comes before the
  prompt. No input or `no` posts nothing. The commands are in order,
  with one note per finding (`tests/cli.rs:31216-31251,31297-31344`).
  The test failed when empty input counted as consent or the first
  note was dropped.
- The key keeps commands on the same issue after sync renumbers B2
  to B3. Giving the commands the old number instead made the test
  change B2 (`tests/cli.rs:30993-31019`). The open-issue test ran the
  printed registry commands and added both notes without a reopen
  (`tests/cli.rs:31055-31076`). No new mutant for this unchanged case.
- The workflow test checks preview and consent, no post on a moved
  head or in audit-only mode, and no push, CI approval or merge
  (`tests/cli.rs:31115-31169`). No new mutant for this unchanged path.
- The safety test prints the path of the kept extra report once when
  the lead gives no clean verdict. A bare `Finding:` gives no preview
  or post, and the next run removes the partial report
  (`tests/cli.rs:29169-29194`). No new mutant for these unchanged
  cases. The no-findings probe found `lead-2`.
- `CONTRIBUTING.md:44-48` and `loop/README.md:502-506` give the same
  steps in the fork's main checkout. No mutant for a text check.
  No contract note IDs are listed. The diff adds no code comments.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check`, and
  `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
  `cargo +1.89 test --locked --quiet` passed (13 lib, 353 CLI).
  `cargo test --locked --quiet --test cli loop_receive_` passed
  (27 tests). All six mutants failed the expected test.

## Not verified

No live GitHub post. Tests and probes use local stubs. The head test
does not cover a move between the last GitHub read and the post.
