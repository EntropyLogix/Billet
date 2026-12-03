# Archive: B46

## Work

The designer, the architect and the contract audit work on `open` issues, not on proposals; `blt` got no new status. Each claims the issue at its start (with `--force`, so open blockers do not stop it) and unclaims at its end. On `proposed` they refuse with `Next: a person approves it`; on a deferred issue they refuse with `Next:` to clear the defer. A contract audit with `changes needed` keeps the claim, so the issue stays out of `blt ready`. From dev or lead, the person can send the issue back with a `designer first:` or `architect first:` note; `dev` is refused until a later ready note. The contract audit writes `contract-audit.md` and a note with its verdict. `status` gives a `Next:` line for each state. `blt-crew work ID` runs the designer and the architect on `open` issues. The `blt revise` path for this was removed.

## Decisions

- Open blockers do not stop the contract roles, and a deferred issue is refused with a `Next:` line. This changed contract item 1; the round 01 decision holds the change, the description was not updated.
- The developer rebased on `main` first, to keep the B45 changes.
- Handoffs are in English from round 02.
- Text for agents is short, simple Basic English with one meaning.

## Rejected points

- Take-over by `blt unclaim` then `blt claim`: `blt` does not let a claimed issue be claimed again, so crew uses `--force`.
- Contract audit taking a `dev` claim: the contract names only `open` issues and contract-role claims.

## Commits

4c5bcfb Run designer and architect on open issues

## Full documents

Full documents commit: aaf6df33d10f1bfab651f2a9736ae06dce84a7a3
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/03758f/review/round-01/audit-lead.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/03758f/review/round-01/decision.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/03758f/review/round-01/handoff.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/03758f/review/round-02/audit-lead.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/03758f/review/round-02/decision.md'
git show 'aaf6df33d10f1bfab651f2a9736ae06dce84a7a3:.blt/docs/03758f/review/round-02/handoff.md'
