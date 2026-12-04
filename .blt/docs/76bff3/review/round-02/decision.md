# Decision: B85, round 02

## Verdict

accepted

## Changes

None. Round 01 changes D1-D8 are done; proof is in `.blt/docs/76bff3/review/round-02/audit-lead.md` ("Verified claims").

## Rejected points

| Point | Reason |
| --- | --- |
| Handoff "Disputed": one inline `svg` with two drawings (wide, tall) | Accepted as is. It is one inline SVG that reflows through CSS, as the design allows; each drawing has the complete loop and the same labels. |
| `figure` has no computed accessible name in Chrome (audit-lead "Not verified") | No change. The long text alternative is the figcaption, read just before the SVG; round 01 D7 allows it, and point 12 is met. |

## Decided by the person

- Point 7 and design "one inline SVG": one `svg` with two drawings, one shown by CSS, is accepted. Contract text not changed.
- Point 12: no `aria-labelledby` on the `figure`; the figcaption stays the text alternative. Contract text not changed.

## Sources

- `.blt/docs/76bff3/review/round-02/audit-lead.md` (the only report of this round)
- `.blt/docs/76bff3/review/round-02/handoff.md`
- `.blt/docs/76bff3/review/round-01/decision.md`
- Contract: `blt show B85`; design: `.blt/docs/76bff3/design.md`
