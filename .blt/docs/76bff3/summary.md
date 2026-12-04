# Archive: B85

## Work

The site (`site/index.html`, `site/styles.css`) now shows both Billet parts. Title, description, og:title and og:description name the issue tracker and the review loop. The hero copy names both. A new full-width section `#blt-loop` ("Review loop for coding agents") on the page's paper colour explains the roles, the supervisor, the command `/blt-loop work ID`, the supported agents and profiles, and that loop files stay in `.blt/docs/`. It links to `loop/README.md` and has install text. One inline SVG has two drawings: a wide one for screens over 760px and a tall one for phones; CSS shows one. Both show all nine roles, the main path, both return loops with their labels, the person start arrow, and a two-way questions and decisions arrow. The figcaption is the long text alternative. Round 01 fixed small phone labels, wrong label places, the section colour, the desktop size and the accessible name.

## Decisions

- Point 12: the contrast of the existing page is enough; no 4.5:1 rule. Reason: the section uses the page's own colours.
- Point 9: every SVG label is 12px or more at a 360px viewport. Reason: a clear measure for "readable on a phone".
- Point 7 and the design's "one inline SVG": one `svg` with two drawings, one shown by CSS, is accepted. Reason: it is one inline SVG that reflows through CSS, as the design allows.
- Point 12: no accessible name on the `figure`; the figcaption stays the text alternative. Reason: it is read just before the SVG.

## Rejected points

- lead-5 contrast of 4.5:1 (WCAG AA): rejected; the page's existing contrast is enough.

## Commits

b3f3753 Show blt-loop on the Billet site

## Full documents

Full documents commit: 27a3e831b87808b388aa1fc5b3b45c65617cbc54
git show '27a3e831b87808b388aa1fc5b3b45c65617cbc54:.blt/docs/76bff3/design.md'
git show '27a3e831b87808b388aa1fc5b3b45c65617cbc54:.blt/docs/76bff3/review/round-01/audit-lead.md'
git show '27a3e831b87808b388aa1fc5b3b45c65617cbc54:.blt/docs/76bff3/review/round-01/decision.md'
git show '27a3e831b87808b388aa1fc5b3b45c65617cbc54:.blt/docs/76bff3/review/round-01/handoff.md'
git show '27a3e831b87808b388aa1fc5b3b45c65617cbc54:.blt/docs/76bff3/review/round-02/audit-lead.md'
git show '27a3e831b87808b388aa1fc5b3b45c65617cbc54:.blt/docs/76bff3/review/round-02/decision.md'
git show '27a3e831b87808b388aa1fc5b3b45c65617cbc54:.blt/docs/76bff3/review/round-02/handoff.md'
