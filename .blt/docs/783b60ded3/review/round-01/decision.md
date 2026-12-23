# Decision: B287, round 01

## Verdict

changes needed

## Changes

### D1 (P3) README: name the local file in the linked-worktree rule

- Change: from lead-1. In the local loop file item, change `It is never read from a linked worktree or a contribution in receive.` so its subject is the local file (for example `The local file is never read from a linked worktree or a contribution in receive.`). Now `It` can mean the person's loop file named in the sentence before. Change no other text.
- Where: `loop/README.md:145-146`
- Done when: the sentence names the local file, so it has one meaning; the handoff table row for this text shows the new text; the README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| Short `cruise --wait` in `loop/roles/navigator.md` (not a full command) | Not a finding: `loop/README.md:861` uses the same short form, and the program prints the full command in the `Listen: always` line (`src/loop/navigate.rs:2370-2378`). |
| Dropped `When Channel: is set` in `loop/roles/navigator.md` | Not a finding: the channel section and listen line print only when a channel is set (`src/loop/navigate.rs:2320-2380`); no rule is lost. |
| Code spans split over two lines in the new navigator paragraph | Not a finding: `loop/roles/navigator.md` has 16 such lines before this round; taste, not the rule. |

## Decided by the person

None. No contract or scope point is changed; no question was needed.

## Sources

- `.blt/docs/783b60ded3/review/round-01/audit-lead.md` (lead; finding lead-1: accepted as D1). No other auditor reports in this round.
