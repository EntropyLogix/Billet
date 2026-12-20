# Decision: B206, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Keep Copy clear of the command

- Change: Give the button and the scrollable command separate space so the button cannot cover command text, even when its label changes. Keep the tab controls, copy and selection behavior, command strings, and JS-off install panels.
- Where: `site/styles.css:893-920,1072-1074`; accepts `lead-1`.
- Done when: Neither OS command intersects `Copy`, `Copied`, or `Selected` at 768x800, on either side of the 760 px breakpoint, or at 320 and 1280 px. At narrow widths the whole command can be reached by scrolling its box. Copy and selection still use the full original string.

### D2 (P2) Raise the contrast of flow arrows

- Change: Give the visible paths and arrowheads in both diagrams enough contrast against the card, including the dashed paths. Keep the approved `#8296c6` marker fill and `5` by `5` size, using a higher-contrast edge if needed.
- Where: `site/styles.css:708-728` and the four markers in `site/index.html`; accepts `lead-2`.
- Done when: The strokes or outlines that make up the path and arrowhead have at least `3:1` contrast with the card at 320, 760, and 1280 px. No label crosses a box edge. The rest of the calm style and the first screen stay as approved.

## Rejected points

| Point | Reason |
| --- | --- |
| None | Both lead findings are in Changes. |

## Decided by the person

- No new contract changes. Adam approved the first screen and asked for the calm trial style in `feedback-7.md`. Keep both; the fixes above enforce the existing install and contrast rules.

## Sources

- `audit-lead.md` (lead only; no gate, extra, or other audit reports in round 06).
- `blt show B206`, `design.md`, `feedback-3.md` through `feedback-7.md`, `calm.css`, the round 03 decision, and the round 06 handoff.
