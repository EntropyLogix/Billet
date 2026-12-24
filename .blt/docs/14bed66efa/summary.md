# Archive: B275

## Work

The navigator start now lists the open chapters of the shared notebook, each with its name and summary on one line, and the command that reads one. With no open chapter it prints nothing about them. Chapter text is not printed. A chapter with a bad `about.md` is named, and the shared section stays. `Chapter:` stays a header line after `Notes:`.

## Decisions

- Closer gate failed on a race test (B278). The person said: run the full gate again, at most two more times; save a pass only on a full green run; stop on any other failure.

## Rejected points

- List `general` in the chapter list: it always exists, and the contract lists custom chapters only.
- Chapter directory with mode 000 hides the shared section: the error is older than this change.

## Commits

56e169c Show shared notebook chapters at navigator start

## Full documents

Full documents commit: b1f64208f915c4c003c951044454fb3959af68d4
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14bed66efa/questions/01-closer.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14bed66efa/review/round-01/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14bed66efa/review/round-01/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14bed66efa/review/round-01/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14bed66efa/review/round-02/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14bed66efa/review/round-02/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14bed66efa/review/round-02/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/14bed66efa/sessions.jsonl'
