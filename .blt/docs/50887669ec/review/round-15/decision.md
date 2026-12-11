# Decision: B129, round 15

## Verdict

changes needed

## Changes

Use `audit-lead.md` of this round only. Both findings are accepted.
Round 14 D1 (HOME) and D2 (named path, other notes not blocked) are
done (see the report). Stage 3 stays open. Do not start stage 4 or
commit this stage as accepted.

### D1 (P1) Do not need a usable TMPDIR for navigator calls

- Change: address lead-1. A missing or read-only TMPDIR (or HOME) must
  not make a navigator command refuse where `v1.5.0` works. Keep the
  round 13 and 14 guarantees: overlapping calls keep both changes or one
  refuses with no change; undo keeps old files, modes and links; a write
  or undo that fails names the path that failed.
- Where: `coord_path` and `Scope` in `src/loop/navigate/batch.rs`,
  `navigate` in `src/loop/navigate.rs`, and their tests.
- Done when: a Unix golden or test runs `navigate topic` with TMPDIR set
  to a missing folder and to a folder with mode `0555`. Each gives exit
  0, the same output and the same notes as the `v1.5.0` script in the
  same setup. The HOME golden and the round 14 overlap, kill, undo and
  late-failure tests still pass, and mutants that drop the lock, the
  rollback or the journal match still fail them.

### D2 (P2) Recover a stopped write from any TMPDIR

- Change: address lead-2. After a stopped navigator call, the next call
  on the same notes, with any TMPDIR and HOME, sees the old state or the
  full change, or refuses and names the real leftover path in the
  `blt-loop: <message>` form of E3. A file that existed before the call
  is never missing where only state outside the notes can put it back.
- Where: `Batch::apply`, `Scope::publish` and `Scope::recover` in
  `src/loop/navigate/batch.rs`, and their tests.
- Done when: a Linux test stops `topic new` at the index rename with
  TMPDIR `A`, then runs `topic other` with TMPDIR `B` (and `A` removed).
  It checks: `index.md` exists with the old or the full new rows, no
  stray `*.tmp.*` files stay after the call, and the second call exits 0
  or names the real leftover path. The test fails when the fix is
  removed.

Run the stage 3 gates of round 12 D1 again, also Windows Clippy. In
night mode no CI run is needed. List the reasons for any new written
goldens, and state in the handoff the limits that stay.

## Rejected points

| Point | Reason |
| --- | --- |
| Overlap of two calls with different TMPDIR values | Not reproduced (report, "Not verified"). The fix for D1 and D2 may change it; the developer states the new limit in the handoff. |
| Unreadable journal blocks all projects; lock folder taken by another user | Not reproduced (report, "Not verified"). Same rule as above. |

## Decided by the person

No contract point changed. D1 follows "only this port: no new behavior"
and E1-E6; D2 follows Done when 3 (all or nothing) and E3 (the real
error). Stage 3 stays in rework under Q3. No question to the person was
needed: both changes follow the contract as written.

## Sources

- `blt show B129` (Change, Done when 3-4, E3, Q3, QB, night mode note).
- `architecture.md` (G3, G7, E1, E3, stage 3).
- `review/round-14/decision.md`, `review/round-15/handoff.md`,
  `review/round-15/audit-lead.md`.
- 1.5.0 script from `git archive v1.5.0 loop`: `nav_write` (line 10639),
  `move` (lines 11064-11066), supervised session TMPDIR (lines 7736,
  7763).
