# Decision: B42, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Keep edits made after the first check

- Change: Do not discard documents that change between the first check
  and the swap. Check the bytes that the command will discard against
  the saved copy. If they differ, stop and preserve the new bytes.
- Where: Archive document checks, swap, and rollback in `crew/bin/crew`;
  CLI archive tests in `tests/cli.rs`.
- Done when: A test saves a new edit after preflight, before the second
  `blt show`. Archive fails, reports no issue done, keeps the edited
  bytes, and leaves HEAD and the index unchanged.

### D2 (P1) Enforce archive commit scope after hooks

- Change: Ensure that a hook cannot put any outside path in the archive
  commit. Keep the stage state of outside files and keep rollback on
  hook failure.
- Where: The Git add and commit steps of `archive_apply` in
  `crew/bin/crew`; CLI archive tests.
- Done when: A `pre-commit` hook tries to stage an edited, unstaged
  `outside.txt`. Either archive completes with only the selected paths
  and leaves the file unstaged, or it fails with no new commit and
  restores the original state. The two-issue failed-hook retry test
  still passes.

### D3 (P1) Do not split an ID argument

- Change: Treat each explicit argument as one candidate. Reject a bad
  ID before any document changes. Keep deduplication after resolution.
- Where: The candidate loop in `role_archive` in `crew/bin/crew`;
  CLI archive tests.
- Done when: One argument containing `B1`, a newline, and `B2` fails;
  both saved issues, their documents and HEAD are unchanged. `archive
  B1 1` still handles B1 once, and two separate valid IDs still work.

### D4 (P1) Stop on lookup or template errors

- Change: Check the release lookup and the summary template render
  before treating the result as an empty release or a written summary.
  Return failure and say that no issues were archived when a step fails.
- Where: `role_archive` and `archive_summary` in `crew/bin/crew`;
  CLI archive tests.
- Done when: A failing `blt list` returns a nonzero archive exit,
  not `No closed issues`. A missing `templates/summary.md` returns a
  nonzero exit with no removal, new summary, or commit. A real empty
  release still returns success and reports that it is empty.

### D5 (P2) Record the work commit made at close

- Change: Keep the work commit from the integration as well as a known
  clean work commit. Use reliable proof that a commit belongs to the
  issue. Do not use the old base or guess from later history.
- Where: `archive_commits` in `crew/bin/crew`; CLI archive tests.
- Done when: A linked-worktree test records a dirty handoff, commits
  and integrates the work, closes the issue, and makes a later
  unrelated commit. `## Commits` names the integrated work commit,
  not the old base, registry commit, or unrelated commit. The two
  existing fingerprint tests still pass.

### D6 (P2) Keep decisions and reasons from old notes

- Change: Summarize the person's choices and reasons from notes even
  when they do not use decision words. Leave routine updates out of
  the short summary. Keep facts from the other named sources and list
  each rejected point once.
- Where: `archive_notes` and `archive_summary` in `crew/bin/crew`;
  CLI archive tests.
- Done when: The summary keeps the choice and reason in a note by
  `person` saying `Use a single command so old scripts still work.`,
  even after 15 routine notes by `dev`. It omits the routine notes.
  The existing decision source and rejection test still passes.

### D7 (P2) Test the archive commit subject

- Change: Add an assertion for the valid archive commit subject.
- Where: A multi-issue archive test in `tests/cli.rs`.
- Done when: `Archive issue documents` passes, and changing it to
  `archive issue documents.` fails the test.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All findings are in the approved contract. |

## Decided by the person

No decision was needed. These changes keep the approved contract.

## Sources

- `blt show B42`
- `.blt/docs/3bb20d/review/round-03/decision.md`
- `.blt/docs/3bb20d/review/round-04/handoff.md`
- `.blt/docs/3bb20d/review/round-04/audit-lead.md` (lead-1 through lead-7)
- `blt-crew status B42` (no other round 04 reports)
