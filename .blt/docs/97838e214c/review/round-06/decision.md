# Decision: B247, round 06

## Verdict

accepted

## Changes

None. Round-05 D1 and D2 are done and checked (`audit-lead.md`, "Round-05 decision"). The README gates pass. Every behavior point of the contract has a test that catches its mutant, except the sorted lock order (lead-1, rare).

## Rejected points

| Point | Reason |
| --- | --- |
| lead-1 (P3) no test for sorted lock order of cross-notebook moves | The code is right (12 parallel opposite moves ended, no deadlock); only a test for a rare timing case is missing. Navigator note 2026-12-22 04:54:45: rarer cases go to proposals. Proposal: a test with cross-notebook moves in both directions at the same time. |
| lead-2 (P3) `say` exits 2 after the record is sent when the cursor cannot be written | Forced failure only (read-only state directory). Proposal: check the cursor lock before writing the record, or report `Message N sent` with the cursor problem. |
| lead-3 (P3) a cursor file with other content prints all foreign records again | Forced failure only (file not made by the tool). Proposal: a named refusal with a repair `Next:` line. |
| `main` moved to `3e13f3f` | Not a fault of this work. Rebase conflicts only in `tests/snapshots/loop/navigate/place/expected.json` and `tests/snapshots/loop/navigate/start/expected.json` (both sides add navigator role text); the closer keeps both additions. The rebased code passed 910 CLI tests, apart from these two snapshot cases. The closer must also commit the untracked `src/loop/navigate/channel.rs`. |

## Decided by the person

None. No contract point changes.

## Sources

- Contract: `cd /config/workspace/Billet && blt show B247` (hash `4cdd5de426ffaa3a`).
- Architecture: `.blt/docs/97838e214c/architecture.md`.
- Contract audit: `.blt/docs/97838e214c/contract-audit.md` (CA1, CA2: done, checked).
- Handoff: `.blt/docs/97838e214c/review/round-06/handoff.md`.
- Previous decision: `.blt/docs/97838e214c/review/round-05/decision.md`.
- Reports: `.blt/docs/97838e214c/review/round-06/audit-lead.md` (lead-1, lead-2, lead-3, all P3). No gate report in this round.
