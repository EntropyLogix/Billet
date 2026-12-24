# Archive: B291

## Work

Only tests changed. The channel wait test and other lock probes in `tests/cli.rs` now retry until a time limit and wait for a visible sign instead of a fixed sleep. The lock probe `wait_lock_free_often` counts the share of free tries (60 tries), put well between the right program and the fault. It fails on the fault 30 of 30, also under load, and passes with the right program, also with a 40 ms delay.

## Decisions

- Disk of /tmp was full: run the full suite again with the default TMPDIR, not another place. Stop only own leftover processes. This was answered by the navigator, inside its contract.

## Rejected points

- Single `try_lock` of `cruise.read.lock`: no program code uses that file, so timing cannot fail it.
- Kept 200 ms sleep after the race: it backs only a negative assert.
- Waiter child left running when a probe fails: same before; not a regression.

## Commits

c91ea08 Let the channel wait test probe the reader lock until a time limit

## Full documents

Full documents commit: b1f64208f915c4c003c951044454fb3959af68d4
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/50804ce00b/questions/03-dev.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/50804ce00b/review/round-01/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/50804ce00b/review/round-01/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/50804ce00b/review/round-01/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/50804ce00b/review/round-02/audit-lead.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/50804ce00b/review/round-02/decision.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/50804ce00b/review/round-02/handoff.md'
git show 'b1f64208f915c4c003c951044454fb3959af68d4:.blt/docs/50804ce00b/sessions.jsonl'
