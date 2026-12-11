# Decision: B129, round 24

## Verdict

changes needed

## Changes

Stage 6 is not accepted yet. D1-D3 of round 23 are done. The next round
has only this fix; do not start stage 7 (Q3).

### D1 (P3) Print "not inside a git repository" only when it is true

- Change: in `code_state`, print `blt-loop: not inside a git repository`
  only when `git rev-parse --show-toplevel` fails in the recorded
  worktree. Print no `blt-loop:` line when blt-loop cannot enter that
  folder, or when the top folder that git names does not exist. Exit code
  and stdout do not change (`now:` stays empty). (lead-1)
- Where: `src/loop/status.rs:619-625`, `src/loop/fingerprint.rs:114-134`;
  `tests/golden/loop/status/**`, `tests/golden/loop/audit/**`.
- Done when: golden cases for `status ID` and `audit ID` cover a recorded
  worktree with no permission (Unix only, G5) and one whose git top folder
  does not exist. They have the exit code, stdout and files of `v1.5.0`,
  and an empty stderr. If the shell error line of 1.5.0 stops a recorded
  case, the case is `written`, with its reason (E1) in the handoff. The
  code of this round fails them. `status/review-worktree-no-git` and
  `audit/review-worktree` still pass.

The README gates, `cargo +1.89 test --locked` and the Windows Clippy
command pass; all goldens pass against the shell and the hand-off. No
push, no CI run and no install from the branch (note of 2026-12-11
05:08:03).

## Rejected points

| Point | Reason |
| --- | --- |
| macOS and Windows runs | Not a finding: by the note of 2026-12-11 05:08:03 the lead checks no CI. |

## Decided by the person

No contract point changed. The person was not asked: the contract (same
bytes, only E1-E6) decides D1.

## Sources

- `blt show B129` (Change, Done when 2-4, Q3, QA, QB, notes of
  2026-12-11); `architecture.md` (G2-G5, E1-E6, stage 6).
- `review/round-23/decision.md`; `review/round-24/handoff.md`;
  `review/round-24/audit-lead.md`, the only report of this round.
