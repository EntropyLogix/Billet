# Decision: B206, round 03

## Verdict

changes needed

## Changes

### D1 (P1) Keep the current topic in step with scroll

- Change: Clear the current topic on the hero and keep it in step with the section in the active band when scrolling in either direction. Keep native topic jumps without JS.
- Where: `site/index.html:795-804`; accepts `lead-1`.
- Done when: In a browser, scroll into Billet, then back to the top: no topic is current. At 1280x800, move the top of Loop from 290 px to 278 px, then back to 290 px: the current link is Billet, Loop, Billet. Check the same return at 320 and 760 px and check all eight topic jumps.

### D2 (P2) Name the two config files

- Change: Say that `loop.json` sets the roles and `.blt/config.json` sets the project mode. Keep the rest of the Loop note.
- Where: `site/index.html:299`; accepts `lead-2`.
- Done when: The note agrees with `main:loop/README.md` and `blt-loop config --show` shows `worktree` when the project sets `loop.mode` in `.blt/config.json`, not in `loop.json`.

### D3 (P2) Keep the old Billet flow link

- Change: Let `#flow` jump to the Billet issue flow. Keep `#billet`, the eight topic labels and their order.
- Where: `site/index.html:74-87`; accepts `lead-3`.
- Done when: A direct load with `#flow` lands at the issue flow with JS on or off, and `#billet` still lands at the Billet section.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All lead findings are in Changes. |

## Decided by the person

- No new contract changes. Adam approved the round 02 page and asked for the three `feedback-5.md` edits. All three are done. Keep them and the approved first screen; fix only the findings above. They enforce the existing scroll, main facts, and deep link rules.

## Sources

- `audit-lead.md` (lead only; no gate, extra, or other reports in the round).
- `blt show B206`, `design.md`, `feedback-3.md`, `feedback-4.md`, `feedback-5.md`, and the round 02 and 03 handoffs.
