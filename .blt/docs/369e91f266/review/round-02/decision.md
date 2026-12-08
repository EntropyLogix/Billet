# Decision: B136, round 02

## Verdict

changes needed

## Changes

### D1 (P1) Send the new close when upstream already has the old code

- Change: When `sync` leaves out a code commit because its change is
  already in the upstream base, let `contribute` treat the old note as
  covered by that base. Do not send a second copy or skip a note whose
  change is missing.
- Where: `loop/bin/loop:7664`, `loop/bin/loop:7835-7856`. Accepts `lead-1`.
- Done when: A test sends round 01, puts the same code change in a
  separate upstream commit, and has `receive` push a candidate. After
  sync, reopen, and close, `contribute` updates the same PR. The base
  has the first change and the PR adds the second. Upstream does not
  move. Keep the round 01 upstream rename test passing.

### D2 (P1) Accept successive pushes by receive

- Change: Accept a tip from successive runs of `receive` only when the
  rebased issue commits and each number change can be proved. Reject
  any other change. Keep the lease on the exact tip that was checked.
- Where: `loop/bin/loop:7962-7973`, `loop/bin/loop:8032-8035`, and
  `loop/bin/loop:8148`. Accepts `lead-2`.
- Done when: A test has `receive` push twice for the same PR, with a new
  upstream issue and one `Renumber` each time. `contribute` updates
  that PR without moving upstream. A test adds a change that is not a
  number change to the first of those two commits and checks refusal.
  Unknown tips and a tip that moves during the gates still stop the push.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both findings need a change. |

## Decided by the person

No new decision. The contract and scope stay the same. Keep the close
retry, the fresh worktree after reopen, and the steps in both guides.

## Sources

- `blt show B136`
- `handoff.md`, round 02
- `decision.md`, round 01
- `audit-lead.md`, round 02 (`lead-1`, `lead-2`)
- `blt-loop status B136`: no other auditor reports
