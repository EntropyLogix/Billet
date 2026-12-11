# Decision: B129, round 16

## Verdict

changes needed

## Changes

Use `audit-lead.md` of this round only. Its one finding is accepted.
Round 15 D1 (TMPDIR) and D2 (recover from any TMPDIR) are done (see the
report). Stage 3 stays open. Do not start stage 4 or commit this stage
as accepted.

### D1 (P2) Test recovery from a journal in a fallback folder

- Change: address lead-1. Add a test; change product code only if the
  test shows a fault.
- Where: `tests/cli.rs`, near
  `loop_navigator_writes_under_a_read_only_notes_root` (`:37575`);
  product code under test: `slot_dirs` and `prepare` in
  `src/loop/navigate/batch.rs`.
- Done when: a Linux test makes a chapter, sets the notes root to mode
  `0555`, stops `topic CHAPTER.NAME` at the rename of the chapter
  `index.md` (fault library, `SIGKILL`), and runs the next call. It
  checks: the chapter `index.md` has the old rows or the full new rows,
  no journal (`.blt-nav-notes-*`) and no `*.tmp.*` file stays, and the
  call exits 0 or names the real leftover path. The test fails when
  `slot_dirs` gives only the locked folder (mutant M6 of the report).

Run the stage 3 gates of round 12 D1 again, also Windows Clippy. In
night mode no CI run is needed.

## Rejected points

| Point | Reason |
| --- | --- |
| `flock` on a folder fails on some file systems | Not reproduced (report, "Not verified"). |
| Loop file lock on `/` when HOME is missing | Not reproduced with two users; short wait only (report, "Not verified"). |

## Decided by the person

No contract point changed. D1 follows round 15 D2 and Done when 3 (all
or nothing). Stage 3 stays in rework under Q3. No question to the person
was needed.

## Sources

- `blt show B129` (Change, Done when 3-4, Q3, QB, night mode note).
- `review/round-15/decision.md`, `review/round-16/handoff.md`,
  `review/round-16/audit-lead.md`.
- 1.5.0 script from `git archive v1.5.0 loop` (probes).
