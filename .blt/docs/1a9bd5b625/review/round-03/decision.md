# Decision: B131, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Replace a renumber pushed by the old receive

- Change: Use local proof of an old receive renumber when the new
  marker is missing. Replace it when another number is needed. Do
  not trust the subject alone or drop the author's work.
- Where: `loop/bin/loop:4975-5010` (lead-1).
- Done when: An old receive pushes a renumber and stops on red CI.
  The author changes the title and main takes the number. The new
  receive merges a candidate with one receive renumber. The author's
  title, files, and commit with a `Renumber` subject stay.

### D2 (P2) Keep the accepted patch when only main moves

- Change: Keep an accepted renumber through a clean rebase when the
  assigned number still fits. Reuse the decision only with the same
  contract, author head, and patch. Keep the final candidate checks.
- Where: `loop/bin/loop:4924-4935,5038-5041,5073-5094` (lead-2).
- Done when: `--audit-only` accepts a renumber. The clock changes
  and main adds an unrelated file. The next run uses the same patch
  ID as a clean rebase of the accepted candidate, prints
  `Audit: accepted in an earlier run (DATE)`, and starts no audit.
  A changed patch, contract, or author head still needs an audit.

### D3 (P2) Test the CI wait on the head pushed by no-audit

- Change: Add a `--no-audit` case with green CI on the old head and
  CI that needs approval on the head receive pushes.
- Where: `tests/cli.rs:28812-28914` (lead-3).
- Done when: The test checks that receive approves CI for the new
  head, waits for green CI, and merges without audit sessions.
  It fails if `--no-audit` skips `receive_wait_ci`.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three lead findings need changes. |

## Decided by the person

No new decision. Keep all contract points and scope as they are.

## Sources

- B131 contract, round 03 `handoff.md`, and the round 02 decision.
- Round 03 `audit-lead.md` (lead-1 through lead-3).
- `blt-loop status B131` showed no other auditor reports.
