# Archive: B228

## Work

Added an optional top-level `"signal"` setting (`"all"`, `"bell"`, or `"off"`) in the loop file, off by default, and applied it to loop-by-hand waits, `blt-loop work` engine waits, and `blt-loop navigate cruise`. Engine waits and cruise signal once per call for new `Stop:` blocks, never again for stops already shown (shared across readers and at cruise end). `navigate cruise` also signals at the end of a run. A wrong value counts as `"off"` without stopping a run, and `blt-loop config --show` shows it and lists the valid values. Updated `loop/roles/config.md` to ask for the setting in one question and `loop/README.md` to document when signals come and how to turn them on.

During review rounds 02 to 07, cruise run file access was unified behind the shared `in_run` helper and `cruise.end.lock` with run ID checks so readers, issue waits, and driver starts only act on their own run, ended cruises are read and signaled once, failed offset writes keep the output, and overlapping stop commands hold one queue lock across read and write.

## Decisions

- Adam (2026-12-20): approved B228 with the setting for the planned release.
- Adam (2026-12-20): signal is off by default; the person turns it on in the loop file.
- Navigator (with Adam's word to decide, rounds 02-07): replaced rename-claim (`*.ended.*`) with `cruise.end.lock` and run ID check, added `in_run` for all cruise run file access, and kept driver starts tied to the caller's run ID.

## Rejected points

- Round 04 lead-2 (lost report on missing/unreadable `events`): proposal only, not a normal-use fault under round 04 rules.
- Round 04 lead-3 (forced offset write failure test gap): proposal only, output is flushed before offset write.
- Round 05 lead-2 (test gap for saved ID on add path): proposal only, real add path saved the right ID.
- Round 06 lead-3 (forced read failure): same proposal as round 04 lead-2.

## Commits

f2fb63e Signal also when work or cruise stops
37317ee Close Signal also when work or cruise stops, off by default

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/feedback-3.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/feedback-4.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/feedback-5.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/feedback-6.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-02/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-02/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-02/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-03/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-03/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-03/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-04/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-04/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-04/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-05/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-05/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-05/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-06/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-06/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-06/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-07/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-07/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/review/round-07/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/0b95efb46d/sessions.jsonl'
