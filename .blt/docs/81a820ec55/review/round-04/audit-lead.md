# Audit: B135, round 04 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `71e631060d983e406afc7ffa989f42bf181fb969`,
diff `6682c705cf36`, untracked `e69de29bb2d1`. The probes did not change
the worktree.

## Findings

### lead-1 (P1) A head change during the fork check does not stop the post

- Where: `loop/bin/loop:5727-5731`, `tests/cli.rs:31377-31388`.
- Problem: The last GitHub head check runs before a separate Git call.
  The comment can post after the head has moved during that call.
- Reproduce: Run `receive_changes_needed` with local GitHub and Git
  stubs and answer `yes`. Return the old head from the GitHub check.
  Have the fork check read the old head, move the head, then return
  its old result. The comment stub runs and sees the new head. If the
  head moves before the GitHub check, the stub does not run.
- Expected: A head change during the fork check stops the post.

### lead-2 (P1) Clearing old reports also deletes other local work

- Where: `loop/bin/loop:5592-5610`, `tests/cli.rs:31390-31433`.
- Problem: The marker says where `receive` saved reports. It does not
  show that all files in the worktree belong to `receive`.
  `git worktree remove --force` deletes other local files too.
- Reproduce: In a temporary Git repo, add `local-draft.txt` beside the
  code in a detached worktree with a report and a `report-owner`
  marker for PR 7. Run `receive_prune_old_reports` for PR 7. Both the
  report and the draft go away. The probe kept an unmarked worktree
  for PR 7 and a marked worktree for PR 8.
- Expected: Clear the old reports for PR 7 but keep other local work.

### lead-3 (P2) A semicolon can make a long note lose the expected result

- Where: `loop/bin/loop:5650-5660`, `tests/cli.rs:31357-31370`.
- Problem: The first semicolon ends the problem in the parser. If the
  problem has a semicolon, the cut can drop the real expected result.
- Reproduce: Use `Finding: src/check.rs:10: skips the limit; ` followed
  by `Extra detail. ` 41 times and `; Reject the bad data.` Run the
  finding and comment functions, then run the emitted `blt note` in a
  temporary registry. Real `blt` takes the 500-character note, but it
  does not contain `Reject the bad data.` Change the first semicolon
  to a period and the note keeps that result.
- Expected: One note fits the limit and keeps the place, problem and
  expected result.

## Verified claims

- Round 03 D1: The test and the local `blt` probe kept all three parts
  for a long finding with one semicolon. The probe found the gap in
  `lead-3`. No mutant: the probe checked the emitted note.
- Round 03 D2 and D3: `loop_receive_stops_for_safety` refused a bare
  `Finding:` without a prompt or a post, printed one `Reports:` path
  for an extra report and no lead report, and cleared it on the next
  run. It caught mutants that kept an empty note (`tests/cli.rs:29174`)
  or printed the report path only for a lead report (`:29164`).
- Round 03 D4: `CONTRIBUTING.md:44-48` and `loop/README.md:502-506`
  give the same steps, in the fork's main checkout, with reopen only
  for a closed issue. No mutant: a text check.
- The key after sync and the open issue: The two comment tests run the
  emitted register commands. The old B2 stays the same, B3 gets the
  notes, and the open issue gets each note once without a reopen.
  The tests caught a fixed B2 for notes (`tests/cli.rs:30988`) and a
  reversed reopen check (`:30946`). The work and contribute lines
  keep the same key (`:31002-31005`).
- `loop_receive_changes_needed_comment_and_reports` checked the order
  of findings, preview and prompt, one note per finding, no post on
  no input or `no`, and one post on `yes`. It caught mutants that
  kept only two notes (`tests/cli.rs:31223`), took empty input as yes
  (`:31199`), or posted twice (`:31281`).
- A moved head before the last GitHub check stops the post
  (`tests/cli.rs:31382-31388`), but `lead-1` shows a later move.
  The expiry test clears old reports even for a closed PR and keeps
  other PRs and an unmarked worktree (`:31390-31433`), but `lead-2`
  shows data loss. No mutants for these points: local probes checked
  both the stated cases and the gaps.
- `loop_receive_workflow_changes_needed_comment` checked the preview,
  one post on `yes`, no post without consent, on a moved head or in
  audit-only mode, and no push, CI approval or merge. It caught
  taking the comment path in audit-only mode (`tests/cli.rs:31105`).
- There are no contract note IDs to check. The diff adds no code
  comments.
- `cargo fmt --all -- --check`, `sh -n loop/bin/loop`,
  `git diff --check`, and
  `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
  The named safety test, three changes tests, and the workflow test
  passed. Both `cargo test --locked --lib --test cli --quiet` and
  `cargo +1.89 test --locked --quiet` passed (13 lib, 353 CLI each).

## Not verified

No live GitHub post. Tests and probes used local stubs. The head probe
does not check the gap between a final GitHub read and the post.
