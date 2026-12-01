# Decision: B42, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Refuse a reopened issue before the swap

- Change: Check that each issue is still closed when archive reads it
  again before replacing its documents. Stop the batch if an issue
  was reopened.
- Where: `archive_apply` in `crew/bin/crew`; archive tests in `tests/cli.rs`.
- Done when: A test uses a `blt` wrapper to reopen an issue before the
  second `blt show`. Archive fails, reports that none were archived,
  keeps the old files, HEAD and the index, and leaves the issue open.

### D2 (P1) Check the archive files after hooks

- Change: Before publishing the commit, make sure each selected
  directory still holds only the summary and that its bytes match
  the summary in the candidate commit. Keep the private index check.
  On failure, keep HEAD and the real index and restore the old docs.
- Where: `archive_candidate`, `archive_apply` and rollback in
  `crew/bin/crew`; archive tests in `tests/cli.rs`.
- Done when: Tests run a `pre-commit` hook that adds an unstaged
  `draft.md` or rewrites the unstaged `summary.md` in the selected
  directory. Archive fails without reporting success, and the old
  docs and HEAD are unchanged. The existing outside-path hook and
  two-issue retry tests still pass.

### D3 (P2) Keep the commits in the proven work range

- Change: Use the range that matches the saved proof. List the
  commits of the work, not only the last commit of the range. Keep
  the clean handoff case and do not guess from unrelated history.
- Where: `archive_commits` and its use of `accepted_on_main` in
  `crew/bin/crew`; archive tests in `tests/cli.rs`.
- Done when: A linked-worktree test makes two work commits and a dirty
  handoff, adds the third work commit at close, and rebases and merges
  the work. With other commits before and after the merge, the
  summary lists exactly the three integrated work commits. It omits
  the base, registry and other commits.

### D4 (P2) Keep a person's choice in a note without `--by`

- Change: Keep choices and reasons from notes even when the note
  has no author label and no word from the current list. Do not
  make the person edit the old note to add a label.
- Where: `archive_notes` in `crew/bin/crew`; archive tests in `tests/cli.rs`.
- Done when: A test adds `Use a single command so old scripts still
  work.` with plain `blt note`, with no `--by`. The summary keeps the
  choice and reason after 15 routine notes by `dev` and omits those
  routine notes. The existing labeled-note test still passes.

### D5 (P2) Keep a short record instead of old round text

- Change: Use the issue, handoff and named decision sources to keep
  the result, the person's choices and reasons, and useful rejected
  points in short Basic English. Do not copy the issue body and every
  round's `Changes` section. Keep the Git links to full files.
- Where: `archive_summary` and `archive_source` in `crew/bin/crew`;
  archive tests in `tests/cli.rs`.
- Done when: A multi-round test has repeated change requests, review
  steps, a lasting choice with a reason, and a later result. The
  summary keeps the choice, reason and result without copying the
  round headings or test steps. It still includes the useful rejected
  point once and its `git show` commands still recover the full files.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All five findings follow the approved contract. |

## Decided by the person

No decision was needed. The contract did not change.

## Sources

- `blt show B42`
- `.blt/docs/3bb20d/review/round-04/decision.md`
- `.blt/docs/3bb20d/review/round-05/handoff.md`
- `.blt/docs/3bb20d/review/round-05/audit-lead.md` (lead-1 through lead-5)
- `blt-crew status B42` (no other round 05 reports)
