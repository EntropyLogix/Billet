# Decision: B85, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Diagram labels readable on a phone (lead-1, point 9)

- Change: make every SVG label, node names and arrow labels, render at 12px or more at a 360px viewport, without horizontal page scroll and without clipping.
- Where: `site/index.html:64` and the SVG text, `site/styles.css:34,37`.
- Done when: the handoff gives, for a 360px viewport, the SVG rendered width and the rendered size of the smallest label (viewBox scale × font size), with the command or reading that shows it, and the size is 12px or more.

### D2 (P2) "person starts /blt-loop work ID" on its own Person→Supervisor action (lead-2, point 7)

- Change: put the label `person starts /blt-loop work ID` on a Person→Supervisor arrow that is separate from the `questions and decisions` connection, as the design says.
- Where: `site/index.html:73,81,108-109`.
- Done when: the label coordinates are next to that arrow and not next to the Designer box.

### D3 (P2) "questions and decisions" goes to the person (lead-3, point 7)

- Change: the `questions and decisions` connection has an arrowhead at Person (both directions is fine).
- Where: `site/index.html:81,107`.
- Done when: the path or its markers show a direction from Supervisor to Person.

### D4 (P2) No label over a node box (lead-4, point 8)

- Change: move `another round, 3 by default` next to the Lead→Developer return path, so that no label crosses a node box or another label.
- Where: `site/index.html:111`.
- Done when: the handoff lists the box of each label and shows none crosses a `rect` or another label.

### D5 (P2) Section colour from the design (lead-5, design)

- Change: use a background colour the design names: the page's paper (`--paper` #f5f1e8) or the muted panel (#e9e4d9). Text and line colours stay the page's existing ones, so the contrast is at the level of the existing page.
- Where: `site/styles.css:34`.
- Done when: `.loop-section` uses one of the two colours.

### D6 (P3) Desktop diagram size and empty space (lead-6)

- Change: end the viewBox near the last content, and on desktop make the diagram use the section width as the design says, not a tall centred column.
- Where: `site/index.html:64`, `site/styles.css:34`.
- Done when: the handoff gives the rendered drawing width and height at a 1280px viewport and the viewBox bottom against the last content.

### D7 (P3) Concise accessible name (lead-7)

- Change: the SVG accessible name is the title only; the long text is the description or the figcaption, not read twice.
- Where: `site/index.html:63-66`.
- Done when: `aria-labelledby` names only the title.

### D8 (P3) Evidence a reader can repeat (lead-8)

- Change: in the next handoff, each evidence row names a command a reader can run, or says it was checked by reading and where.
- Where: `.blt/docs/76bff3/review/round-02/handoff.md`.
- Done when: no row cites a check that is not in the repository or in the row.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-5: text contrast 4.5:1 (WCAG AA) | The person decided that the contrast of the existing page is sufficient for point 12; only the design colour (D5) is required. |

## Decided by the person

- Point 12 "sufficient contrast": the contrast level of the existing page is enough; no 4.5:1 rule. Contract text not changed.
- Point 9 "readable on a phone": every SVG label at 12px or more at a 360px viewport, for this issue. Kept in this decision; contract text not changed.
- All P3 findings (lead-6, lead-7, lead-8) are fixed in this round.

## Sources

- `.blt/docs/76bff3/review/round-01/audit-lead.md` (the only report of this round)
- `.blt/docs/76bff3/review/round-01/handoff.md`
- Contract: `blt show B85`; design: `.blt/docs/76bff3/design.md`
