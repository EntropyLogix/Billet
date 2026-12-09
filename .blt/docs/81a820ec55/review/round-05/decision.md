# Decision: B135, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Keep a worktree with a paused rebase

- Change: Accept `lead-1`. Clear the saved reports for the same
  PR but keep the worktree and its Git state when an operation is
  in progress, even at the old detached head with clean file status.
- Where: `loop/bin/loop:5634-5647`, `tests/cli.rs:31489-31515`.
- Done when: Pause a rebase at the old report head with a local commit
  waiting to be applied. Run receive for the same PR. The old reports
  are gone, the rebase can continue, and the local change is kept.
  A report-only worktree can still be removed.

### D2 (P2) Refuse a changes verdict with no findings

- Change: Accept `lead-2`. Do not make notes from lead text that gives
  no finding. Keep the report path and refuse without a preview or post.
- Where: `loop/bin/loop:5708-5715,5753-5759`, `tests/cli.rs:29169-29194`.
- Done when: `No findings.` followed by `Verdict: changes needed`
  gives no preview, prompt, or post, even on `yes`. The path for the
  saved report is printed. Real findings still give one note each.

### D3 (P2) Keep the main result in a long note

- Change: Accept `lead-3`. Make the place, problem, and result clear to
  the parser before it cuts a long note. Semicolons in a part must not
  cause the main result to be lost.
- Where: `loop/roles/receive-audit.md:12-16`, `loop/bin/loop:5693-5705`,
  `tests/cli.rs:31371-31432`.
- Done when: Real `blt` takes one note for the long example in `lead-3`.
  It has `src/queue.rs:40`, `accepts a stale token` and
  `Return HTTP 409 for a stale token.` within 500 characters. The
  existing short and long cases still pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three findings were reproduced with local probes. |

## Decided by the person

No change to the contract. No design or architecture step was requested.

## Sources

- B135 description, round 05 `handoff.md`, and round 04 `decision.md`.
- Round 05 `audit-lead.md`: accepted `lead-1`, `lead-2`, and `lead-3`.
  No other auditor report was present.
