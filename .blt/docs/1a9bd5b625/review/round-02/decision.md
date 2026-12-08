# Decision: B131, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Keep the accepted renumber candidate for the next run

- Change: Keep the accepted renumber candidate across runs with
  the same base, incoming head, and contract. Check the candidate
  again before push. Do not widen the rule for a changed patch.
- Where: `loop/bin/loop:5047-5067,6042-6049,6074-6080` (lead-1).
- Done when: Audit a PR that needs a renumber with `--audit-only`.
  Wait until the clock changes. Take the PR with the same base,
  fork head, and contract. The run uses the same candidate, prints
  the earlier acceptance, starts no audit sessions, and still needs
  green CI for the head it pushes.

### D2 (P2) Keep proof of a push by `--no-audit`

- Change: Store proof of the head pushed by receive in either mode.
  Use it to check a prior local acceptance only for the same
  contract and change. A skipped audit is not an acceptance.
- Where: `loop/bin/loop:5320-5329,6065-6068,6139-6148` (lead-2).
- Done when: Audit a PR with `--audit-only`, then move main outside
  the PR diff. Run `--no-audit` and let it push the clean rebase
  and stop on red CI. With green CI, a normal run reuses the prior
  acceptance. Without a prior acceptance, or with a new author head,
  changed contract, or changed patch, a normal run audits again.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both lead findings need changes. |

## Decided by the person

No new decision. Keep the issue text and scope as they are.

## Sources

- B131 contract, `handoff.md`, and `audit-lead.md` for round 02.
- `decision.md` for round 01. All five changes were checked.
- `blt-loop status B131` showed no other auditor reports to use.
