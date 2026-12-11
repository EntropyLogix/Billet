# Decision: B129, round 14

## Verdict

changes needed

## Changes

Use `audit-lead.md` of this round only. Both findings are accepted.
Round 13 D1-D7 are done (see the report). Stage 3 stays open. Do not
start stage 4 or commit this stage as accepted.

### D1 (P1) Do not need a usable HOME for navigator calls

- Change: address lead-1. A missing or read-only HOME must not make a
  navigator command refuse where `v1.5.0` works. Keep the round 13
  D1 and D2 guarantees: overlapping calls keep both changes or one
  refuses with no change; a call after a stopped write sees the old
  state or the full change, with no stray files; undo keeps old
  files, modes and links. A write that fails names the path that
  failed.
- Where: `Scope` and `Batch::commit` in `src/loop/navigate/batch.rs`,
  `navigate` in `src/loop/navigate.rs`, and their tests.
- Done when: a Unix test runs `navigate topic` with HOME set to a
  missing folder and with HOME mode `0555`. Each gives exit 0, the
  same output and the same notes as the `v1.5.0` script in the same
  setup. The round 13 overlap, kill and late-failure tests still
  pass, and a mutant that drops the lock or the rollback still fails
  them.

### D2 (P2) Name the path when a stopped change cannot be undone

- Change: address lead-2. When the undo of a stopped change fails,
  refuse with the path that cannot be put back, in the
  `blt-loop: <message>` form of E3. A call whose notes and loop file
  that change does not touch is not blocked by it.
- Where: recovery in `src/loop/navigate/batch.rs` and the refusal in
  `src/loop/navigate.rs`.
- Done when: a Linux test stops a `topic` call at the index rename,
  makes the topic folder read-only, and checks: a call on the same
  notes exits 2 and names that folder or file; a `make` in another
  project exits 0; after the mode is put back, the next call on the
  first notes rolls back and works.

Run the stage 3 gates of round 12 D1 again, also Windows Clippy. In
night mode no CI run is needed. List the reasons for any new written
goldens.

## Rejected points

| Point | Reason |
| --- | --- |
| One lock for calls with different HOME values or Windows logon sessions | Not reproduced; the handoff names this limit. A fix for D1 may change it; then the developer states the new limit in the handoff. |

## Decided by the person

No contract point changed. D1 follows "only this port: no new behavior"
and E1-E6; D2 follows E3 (the real error). Stage 3 stays in rework
under Q3.

## Sources

- `blt show B129` (Change, Done when 3-4, E3, Q3, QB, night mode note).
- `architecture.md` (G3, G7, E1, E3, stage 3).
- `review/round-13/decision.md`, `review/round-14/handoff.md`,
  `review/round-14/audit-lead.md`.
