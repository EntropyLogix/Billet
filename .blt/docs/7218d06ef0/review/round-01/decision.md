# Decision: B107, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Match the tall text to the page text

- Change: Accept `lead-1`. Reduce the shown node text in both tall diagrams so it is no larger than the 16 px body text at 760 px. Keep the 320 px text readable.
- Where: `site/styles.css`, tall styles for the loop figure and fork figure.
- Done when: At 760 px in a browser, computed SVG font size times the SVG screen scale is at most 16 px for every visible label. At 320, 760 and 1280 px neither diagram clips labels or arrows, the page does not scroll sideways, and `--no-loop` stays on one line.

### D2 (P2) Give the right result for each case

- Change: Accept `lead-2`. For an issue open upstream, say that `contribute` sends the local close with the upstream number; an issue still open in the fork cannot be sent. For an issue closed upstream, say that `sync` leaves its upstream files in place and drops only commits that become empty. Say that `receive` stops for a pull request that is no longer open, not just for a closed issue. Limit the last row to a second run after a merge. Keep all five rows and four columns.
- Where: `loop/README.md`, `Issue numbers in a fork`. This decision takes the place of the old table wording in `design.md` for these points.
- Done when: The cells agree with `fork_contribute`, `fork_pick` and `receive_check_pr` in `loop/bin/loop`, and the other cases and summary stay in place.

### D3 (P2) Fix the pull request example

- Change: Accept `lead-3`. Use `PR #2: B118 became B122, then B130; PR #3: B102 kept its number.` in place of the old example.
- Where: `loop/README.md`, `Issue numbers in a fork`. The B107 contract gives the new text in place of the old example in `design.md`.
- Done when: The section has that exact example.

### D4 (P3) Match the fork figure to the design

- Change: Accept `lead-4`. Put the `FORK FLOW` eyebrow inside the fork figure, directly after the loop figure. Indent the two owner nodes in the tall diagram. Use `loop-node`, `loop-path` and `loop-label` in both SVGs; keep the fork-specific styles scoped to this figure.
- Where: `site/index.html`, fork figure; `site/styles.css`, fork SVG styles.
- Done when: The two figures are next to each other in the DOM. Both views still show the same words and steps. In the tall view the owner nodes have a different x center from the contributor nodes, with no crossed label or viewBox edge.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All four findings need changes. |

## Decided by the person

The person approved the two exact replacement bullets in B107. In `Change`, the table now covers an issue open upstream, a closed one whose empty commits `sync` drops, and a second `receive` after a merge. The PR #2 and #3 example is fixed there and in `Design and acceptance criteria`. No change to commands or their scope was approved.

## Sources

- `blt show B107`, the person-approved contract update, and `.blt/docs/7218d06ef0/design.md`.
- `.blt/docs/7218d06ef0/review/round-01/handoff.md` and `.blt/docs/7218d06ef0/review/round-01/audit-lead.md`. No extra reports in this round.
