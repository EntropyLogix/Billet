# Audit: B135, round 02 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `71e631060d983e406afc7ffa989f42bf181fb969`,
diff `e288b034d2be`, untracked `e69de29bb2d1`.

## Findings

### lead-1 (P1) Report cleanup can delete other work

- Where: `loop/bin/loop:5582-5594,6276-6279`.
- Problem: Cleanup checks the path and Git repository, but not that
  `receive` made the worktree or kept a report there. It can remove a
  worktree on a branch and delete its untracked files.
- Reproduce: In a copy of the local PR test, add a linked worktree on
  branch `manual-work` at `oxstate/blt-loop/receive/blt-loop-pr-7-manual/pr`.
  Write an untracked `keep.txt` there. Close PR 7 in the `gh` stub and
  run `receive 7`. It refuses the closed PR and removes its old reports,
  but it also removes `keep.txt` and its worktree.
- Expected: Remove only report workspaces kept by `receive` for this
  PR. Keep the other worktree and its files.

### lead-2 (P2) The comment fails when the issue is already open

- Where: `loop/bin/loop:5659-5663`; `loop/README.md:512-514`.
- Problem: `receive` takes the contract from an issue a PR changes, not
  just one it closes. The comment always tells the author to reopen it.
  If the issue is already open after sync, `blt reopen` fails before the
  notes can be added when the commands are run as a list.
- Reproduce: In a local fork, send a PR that adds a note to an open
  upstream issue and changes `feature.txt`. Give the lead one finding
  and answer `yes` to post through the `gh` stub. Run sync in the fork;
  the issue is still open. Run the printed `blt` commands with `sh -eu`.
  `blt reopen` stops with `blt: issue B2 is already open`.
- Expected: The author can run the commands without editing them. Add
  the finding to the open issue; still reopen a closed issue first.

## Verified claims

- `loop_receive_changes_needed_comment_and_reports` checks the order
  of the verdict, findings, comment and prompt, no post on no answer or
  `no`, one post on `yes`, and no post on a moved head
  (`tests/cli.rs:31114-31160,31194-31241,31287-31292`). It also checks
  one note per finding and runs the quoted notes and a cut long note
  with the real `blt` (`31205-31241,31257-31272`). A PR without an issue
  gets the findings without commands for an issue it does not have
  (`31322-31340`).
- Round 01 D1: `loop_receive_changes_comment_uses_the_issue_key_after_sync`
  moves the author's B2 to B3, runs the printed reopen and note commands,
  checks that upstream B2 stays the same, and checks the key in `work`
  and `contribute` (`tests/cli.rs:30935-30985`).
- Round 01 D2: `loop_receive_workflow_changes_needed_comment` checks
  the comment, consent and the head check for a workflow PR. It checks
  that audit-only posts nothing and none of these runs pushes, approves
  CI or merges (`tests/cli.rs:30989-31079`).
- Round 01 D3: `loop_receive_changes_needed_comment_and_reports` checks
  that the next run removes old PR 7 reports, even for a closed PR,
  and keeps PR 8 reports (`tests/cli.rs:31163-31192,31242-31256,31294-31320`).
  `loop_receive_replaces_old_renumber` also passes in the full suites.
  The cleanup goes beyond reports in the case in `lead-1`.
- Six separate mutants failed at the checks for consent (`31118`),
  moved head (`31291`), note count (`31142`), issue key (`30967`),
  workflow verdict (`31036`), and old report removal (`31242`). The
  other checks cover text and layout, or were run as local probes; no
  more mutants were needed.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`,
  `cargo clippy --locked --all-targets --quiet -- -D warnings`,
  `cargo +1.89 test --locked --quiet`, and
  `cargo test --locked --lib --test cli --quiet` passed. Both test runs
  passed 13 lib tests and 352 CLI tests. No contract note IDs were
  listed. The probes left Git status unchanged in both checkouts.

## Not verified

- No live GitHub comment was posted. The local `gh` stub recorded the
  calls and comment bodies.
