# Decision: B159, round 04

## Verdict

changes needed

## Changes

### D1 (P1) Keep old move rows out of a new topic with the same name

- Finding: `lead-1` accepted.
- Change: Treat a 1.5.x row with a move link as left behind by the move,
  even when its old topic name exists again. Keep the row in chapter
  history and out of that topic's history and removal. Keep its number,
  dates, text and link. Do not guess from free text.
- Where: `src/loop/navigate/model.rs`, navigator CLI tests.
- Done when: With the 1.5.0 notes from `lead-1`, reads do not change any
  file. Topic history does not include the old moved row. Removing the
  new topic does not list or delete that row. Chapter history still gives
  its link, and the destination stays unchanged.

### D2 (P1) Keep dangling old move IDs out of new work

- Finding: `lead-2` accepted.
- Change: Keep IDs from old move links when assigning new thread numbers
  in `open` and whole-topic moves, not only when renaming a chapter.
  Keep the limit with the write. Do not bind an old link to new work.
- Where: `src/loop/navigate/model.rs`, `src/loop/navigate/edits.rs`,
  navigator CLI tests.
- Done when: In the `lead-2` fixture, creating `gamma` and either opening
  a thread there or moving an open thread there does not use `gamma.T1`.
  The old link stays unchanged; no new note uses that ID. The limit
  holds in a new call, and the round 03 rename checks still pass.

### D3 (P1) Read valid local Git settings without calling Git

- Finding: `lead-3` accepted.
- Change: Read a continued local config value as Git does. Do not
  reject a normal main checkout for a conditional include that does not
  apply. Do not guess when the config could change the main checkout
  result. Keep `BLT_DIR` and the refusal for a bare main repository.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Done when: In both `lead-3` cases, `show` reads the main decision and
  `remove` removes only that decision. The shim records no Git call.
  The branch notes, both registries and both Git indexes stay unchanged.
  The round 03 bare and local include tests and the README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three findings are in the current contract. |

## Decided by the person

No new contract or scope decision was needed. No contract text changed.

## Sources

- Round 04 `audit-lead.md`: only auditor report, `lead-1` through `lead-3`.
- Round 04 `handoff.md`, round 03 `decision.md`, B159, `design.md` and
  `architecture.md`.
