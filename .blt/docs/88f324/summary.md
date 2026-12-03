# Archive: B45

## Work

Archive became a local step after close, not part of a release. `blt-crew archive ID...` starts the archivist for the named closed issues; with no ID it is refused with its usage. `--release NAME` and the check of `origin` were removed; the check that `HEAD` holds the full documents stays. `archive --finish ID...` checks each `summary.md`, removes the other documents from the working tree, adds an archivist note, and makes no commit. `blt-crew close ID...` makes one `Archive issue documents` commit with only those files; a person can also commit by hand. New optional archive audit (`blt-crew audit ID...`, role `archive-audit.md`) checks the summaries, writes no file, and adds an `archive-auditor` note. `status` and refusals give a `Next:` line for each state of a closed issue. Docs, usage and tests were updated.

## Decisions

- Archive and archive audit always take IDs; for many issues the person names them. The contract was changed with the person's approval.
- The developer rebased on `main` first, to keep the B47 changes.
- Handoffs are in English from round 02.
- Text for agents is short, simple Basic English with one meaning.

## Rejected points

None.

## Commits

c660388 Archive issue documents locally without a commit

## Full documents

Full documents commit: aaf6df33d10f1bfab651f2a9736ae06dce84a7a3
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/88f324/review/round-01/audit-lead.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/88f324/review/round-01/decision.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/88f324/review/round-01/handoff.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/88f324/review/round-02/audit-lead.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/88f324/review/round-02/decision.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/88f324/review/round-02/handoff.md'
