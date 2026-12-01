# Audit: B42, round 04 (lead)

## Verdict

changes needed

## Code state

Crew reported that the code matches the round 04 handoff. I did not
change the worktree. I ran the tests and probes in temporary copies.

## Findings

### lead-1 (P1) Archive drops an edit made after the check

- Where: `crew/bin/crew:1465,1524-1545`.
- Problem: The first pass checks saved bytes. The next pass checks only
  the path type. It can remove a new edit that is not in Git.
- Reproduce: Commit `old.md` with `saved bytes`. Change it to `new
  unsaved bytes` after the first pass, before the second `blt show`.
  A test shim for `blt` timed this edit. Archive returned 0, removed
  `old.md`, and `git show HEAD^:PATH` still gave only `saved bytes`.
- Expected: Refuse and keep the new bytes, HEAD, and the index.

### lead-2 (P1) A commit hook puts an outside file in the archive commit

- Where: `crew/bin/crew:1547-1553`.
- Problem: `git commit --only` gives the hook an index it can change.
  The command does not check the final paths.
- Reproduce: Commit `outside.txt`, edit it, and install a `pre-commit`
  hook that runs `git add -- outside.txt`. Archive one closed issue.
  The command returned 0, `git show --name-only HEAD` listed
  `outside.txt`, and `git status --porcelain` showed `MM outside.txt`.
- Expected: The archive must not commit the file or change its stage
  state. A hook that rejects the commit must still cause safe rollback.

### lead-3 (P1) One bad ID argument archives two issues

- Where: `crew/bin/crew:1571-1587`.
- Problem: The command joins arguments with newlines, then reads them
  as lines. A newline inside one argument becomes an ID separator.
- Reproduce: With saved documents for closed B1 and B2, pass a single
  argument with the bytes `B1\nB2`. `blt show` rejected that argument;
  `crew archive` returned 0 and replaced the documents of both issues.
- Expected: Reject the one bad argument and leave both issues and
  HEAD as they were.

### lead-4 (P1) Archive reports success when a required step fails

- Where: `crew/bin/crew:1410,1565-1568`.
- Problem: The release lookup and template render pipe errors to tools
  that can still exit 0. Neither error stops the archive.
- Reproduce: In a saved R1 fixture, make `blt list` return 2 with a
  diagnostic. `archive --release R1` returned 0 and said there were
  no closed issues. In a separate crew copy without
  `templates/summary.md`, `archive B2` returned 0 after a `sed` error,
  removed the old document, and wrote a summary with no title.
- Expected: Fail, show the cause and that nothing was archived, and
  leave HEAD and the documents as they were.

### lead-5 (P2) The summary omits the commit made by the closer

- Where: `crew/bin/crew:1361-1378`; `crew/roles/closer-branch.md:9-35`.
- Problem: Only a clean handoff HEAD can enter `## Commits`. A handoff
  before the code commit is normal: the closer later commits the
  reviewed work, rebases it, and merges it.
- Reproduce: Record a dirty handoff in a linked worktree. Follow the
  closer steps: commit the work, rebase and merge, close, and commit
  the registry. Add an unrelated commit. Archive the issue. The
  command returned 0 with an empty `## Commits` section.
- Expected: List the integrated work commit. Leave out the old base,
  the registry commit, and the unrelated commit.

### lead-6 (P2) The summary drops a person's decision in an old note

- Where: `crew/bin/crew:1343-1358,1416-1418`.
- Problem: A note older than the last 12 must use one of a few words
  to be kept. A clear choice and reason can use none of those words.
- Reproduce: Add a note by `person`: `Use a single command so old
  scripts still work.` Add 15 routine notes by `dev`, close and save
  the issue, then archive. The summary omitted the person's note and
  copied 12 routine notes.
- Expected: Keep the choice and why it was made. Do not fill the
  short summary with routine notes.

### lead-7 (P2) Tests do not protect the commit subject rule

- Where: `crew/bin/crew:1549`, `tests/cli.rs:10548,10967`.
- Problem: Both multi-issue tests check the paths and commit count,
  but not the subject. The current subject is valid.
- Reproduce: Set the subject to `archive issue documents.` in a copy.
  Both tests still pass (mutant M5).
- Expected: A test protects a valid archive commit subject and fails
  for M5.

## Verified claims

- `sh -n crew/bin/crew`, `git diff --check`, `cargo fmt --all -- --check`,
  and `cargo clippy --locked --all-targets -- -D warnings` passed.
  `cargo test --locked --test cli crew_archiv` passed all 14 tests.
  `cargo test --locked --lib --test cli` and `cargo +1.89 test --locked`
  passed, with 130 CLI tests each.
- I read the handoff assertions. D1 checks the hidden edit and HEAD
  (`tests/cli.rs:10892-10901`); D2 checks the link targets and index
  (`10932-10952`); D3 checks rollback and retry (`10981-11024`);
  D4 checks one result and the old bytes (`11034-11055`). The new
  findings cover cases those tests do not exercise.
- D5 keeps a clean fingerprint commit and leaves out the later commit
  and a dirty fingerprint's base (`10834-10860`). It does not cover
  the closer case in lead-5. D6 keeps the seeded note, reason, design,
  and architecture, and removes a repeated rejection (`11109-11123`).
  It misses lead-6. D7 recovers files with spaces and a quote and two
  old summaries (`11146-11167`). D8 checks the batch, release, paths,
  status, `blt check`, and `flow` (`10580-10648,10999-11024,7356-7358`).
- I ran one mutant at a time. These are the changes and test results:

| Mutant | Change | Result |
| --- | --- | --- |
| M1 (contract 1) | Drop the release filter | Killed: outside release file removed |
| M1b (contract 1) | Take only the first explicit ID | Killed: second ID missing from failure output |
| M2a (contract 2) | Do not check closed status | Killed: open issue gate missing |
| M2b (contract 2) | Do not skip an archived issue | Killed: second run archives it again |
| M2c (contract 2) | Do not check upstream | Killed: archive succeeds when it must refuse |
| M2d (D1) | Skip the byte check | Killed: index flag check still refuses, but with a different message |
| M2e (D2) | Skip the summary link check | Killed: expected unsafe-path refusal missing |
| M3a (contract 3) | Omit the work commit line | Killed: expected work commit missing |
| M3b (D6) | Drop the architecture source | Killed: expected fact missing |
| M3c (D7) | Use paths relative to the registry for `git show` | Killed: Git cannot read the nested path |
| M4 (contract 4) | Commit the whole index | Killed: outside file no longer staged |
| M5 (contract 5) | Use `archive issue documents.` as the subject | Survived: lead-7 |
| M6 (contract 6) | Drop the `Read:` line | Killed: status no longer lists the summary |
| M7 (contract 7) | Skip rollback | Killed: index bytes differ |
| M8 (contract 8) | Drop the archive row from `flow` | Killed: the row is missing |
| MD4 (D4) | Skip ID deduplication | Killed: one issue is prepared twice |

## Not verified

None.
