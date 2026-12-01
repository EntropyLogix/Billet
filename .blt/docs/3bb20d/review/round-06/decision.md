# Decision: B42, round 06

## Verdict

changes needed

## Changes

### D1 (P2) Move only the B42 work to a branch from the current main

- Change: The worktree `../Billet-b42` is on `0c71dbe` and holds old
  copies of other issues' work that is now on `main` (`5e62594`
  contract audit, `2ae09ae` memory). Put only the B42 changes on a
  branch from the current `main`, in `../Billet-b42`. The person
  allows you to drop these old copies. Keep every B42 change: save it
  first as a patch in the project's `tmp/`. Do this step first, then
  do D2 and D3 there.
- Where: `/config/workspace/Billet-b42`, branch `b42-add-archivist`.
- Done when: `git merge-base HEAD main` is the tip of `main` when you
  start. `git diff main` outside `.blt` changes only B42 files. These
  files are byte-identical to `main`: `crew/roles/contract-audit.md`,
  `crew/templates/contract-audit.md`, `crew/roles/architect.md`,
  `crew/roles/designer.md`, `crew/roles/lead.md`, `src/mcp.rs`,
  `src/instructions.rs`. In `README.md`, `SPEC.md`, `crew/roles/dev.md`,
  `src/commands.rs`, `crew/SKILL.md` and `crew/README.md` only the
  archive text differs from `main`. The gates of the README pass there.
  The handoff is made with `blt-crew dev B42` and records the new
  `Fingerprint:`.

### D2 (P2) Make the archivist an agent role that writes the summaries

- Change: The person decided: the archivist is an agent role, not a
  script that picks text. Make two steps.
  1. `blt-crew archive ID...` and `blt-crew archive --release NAME`
     run all checks of contract point 2 as now (refuse an issue that is
     not closed, skip an archived issue, refuse documents not in a
     commit or not on the upstream), before any change. Then they print
     a role like the other roles: `Role:  archivist`, the issues, the
     `Full documents commit:` (current HEAD, which holds the documents),
     `Read:` (each `blt show ID` and each documents directory),
     `Write:` (each `.blt/docs/KEY/summary.md`), the instructions from a
     new `crew/roles/archivist.md`, and the exact finish command:
     `blt-crew archive --finish ID...` with the same issues.
  2. The instructions tell the agent to write each `summary.md` from
     `crew/templates/summary.md`, read the issue, its notes, its
     documents and `git log`, and write, in short simple Basic English
     (AGENTS.md): `## Work` what the issue changed in the product, not
     what the last round fixed; `## Decisions` only the person's choices
     with their reasons, no routine review lines; `## Rejected points`
     only points useful later; `## Commits` the commits of the work
     found in Git, or one line that says they were not found and names
     the commit that closed the issue; `## Full documents` the full
     documents commit and one `git show COMMIT:PATH` line for each old
     file. The agent changes no other file and then runs the finish
     command.
  3. `blt-crew archive --finish ID...` runs the point 2 checks again,
     with one new file `summary.md` allowed in each directory. It
     checks each summary: a regular file, the template headings in
     order, and a `git show COMMIT:PATH` line for each old file, where
     COMMIT holds that file with its current bytes. Then it removes the
     other files and makes the one commit with the current safe steps
     (private index, hook checks, restore on failure, same message).
     On any refusal nothing changes and it says which issues are done
     and how to go on (contract point 7).
  Remove the code that builds summaries by rules (`archive_summary`,
  `archive_source`, `archive_notes`, `archive_commits`,
  `archive_commit_range`) and their tests. Update `crew/SKILL.md`,
  `crew/README.md` and `blt-crew flow` for the two steps (contract
  point 8).
- Where: `role_archive`, `archive_one`, `archive_apply`,
  `archive_candidate` in `crew/bin/crew`; new `crew/roles/archivist.md`;
  `crew/templates/summary.md`; `crew/SKILL.md`; `crew/README.md`;
  archive tests in `tests/cli.rs`.
- Done when: Tests show: the start step prints `Role:  archivist`,
  `Write:` with each summary path and the finish command, and changes
  no file; the start refusals of point 2 and `--release` work as now;
  `--finish` refuses, with nothing changed (HEAD, index, documents),
  when a summary is missing, misses a template heading, misses a
  `git show` line for an old file, names a commit that does not hold
  the file bytes, when another new file is in the directory, when an
  old document changed, and when the issue was reopened; `--finish`
  succeeds with one `Archive issue documents` commit that holds only
  summaries and removals, nothing outside `.blt/docs/KEY/` changes,
  `status` shows `Archived: yes` and `blt check` passes; the hook tests
  and the two-issue retry test still pass. Each `git show` line in a
  summary written by a test returns the old bytes. These mutants are
  killed: no heading check, no `git show` check, extra new file allowed,
  no closed check in `--finish`.

### D3 (P3) Test the summary in a role's `Read:` list

- Change: `collect` adds `summary.md (archive summary)` to a role's
  `Read:` list. Test it, or remove the line if no role needs it.
- Where: `collect` in `crew/bin/crew`; `tests/cli.rs`.
- Done when: The mutant `false && add_document` for `summary.md` in
  `collect` is killed, or the line and its text in the docs are gone.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1, lead-2, lead-3 as fixes to the rules that pick text | The person chose an agent role (D2). The rules are removed; D2 makes the agent write the work, the choices with reasons and the commits. |
| lead-4 (stray `None.` and empty table) | The code that makes it is removed in D2. |
| M04 survives (only the porcelain check removed) | Equivalent: `archive_documents_match` refuses the same cases; M04b, which removes both, is killed. |
| M16 survives (`--release` list without `--status closed`) | Equivalent: `blt update --release` refuses an open issue and `blt reopen` clears the release. |

## Decided by the person

- The archivist is an agent role: crew checks, the agent writes each
  `summary.md`, crew checks again and commits (D2). Reason: rules that
  pick text cannot make a short Basic English record; on real Billet
  history they gave the last round's text, routine lines and empty
  commit lists.
- Move only the B42 work to a branch from the current `main` and drop
  the old copies of other issues' work in `../Billet-b42` (D1), as in
  B38.

## Sources

- `blt show B42`
- `.blt/docs/3bb20d/review/round-05/decision.md`
- `.blt/docs/3bb20d/review/round-06/handoff.md`
- `.blt/docs/3bb20d/review/round-06/audit-lead.md` (lead-1 to lead-6)
- `blt-crew status B42` (no other round 06 reports)
