# Handoff: B85, round 02

## Summary

Round 01 fixes D1-D8. The diagram is one inline `svg` with two drawings: a wide drawing for screens over 760px and a tall drawing for the existing mobile breakpoint. CSS shows one of them. One viewBox cannot give 12px labels at 360px and also fill the 1120px section width without labels of 42px or more on desktop, so each width gets its own drawing. The design allows this: "It may reflow through CSS, but its labels and arrows stay part of the SVG".

## Changes

- `site/index.html:62-171`: new figure. Outer `svg.loop-diagram` (`role="img"`, `aria-labelledby="loop-diagram-title"` only, no `desc`) holds the shared marker and two nested `svg`: `.loop-wide` (`viewBox="0 0 1124 596"`, two rows of four boxes, Person above Supervisor) and `.loop-tall` (`viewBox="0 0 400 1024"`, one column). Both drawings have the same nodes, arrows and labels.
- Person and Supervisor: a separate `person starts /blt-loop work ID` arrow from Person to Supervisor, and a separate `questions and decisions` arrow with arrowheads at both ends (Supervisor to Person and back).
- `another round, 3 by default` is under (wide) or left of (tall) the Lead to Developer return path, not on a box.
- Optional roles have the text `(optional)` on a second line in their box.
- Figcaption: the long text alternative; it now says "The supervisor brings questions and decisions to the person."
- `site/styles.css:34`: `.loop-section` background is `var(--paper)` with a bottom `var(--line)` border; node fill `#fffdf8` (the page's `.paper` colour); command background `#e9e4d9`; install border `var(--line)`; `.loop-diagram` uses `aspect-ratio` (1124/596, and 400/1024 under 760px); tall drawing labels 16 and nodes 18 viewBox units, wide drawing labels 20 and nodes 22.
- `site/styles.css:37` (mobile): `.loop-wide` hidden, `.loop-tall` shown.

## Evidence

Browser checks ran in Chrome for Testing 153 headless shell (fonts: DejaVu Sans only, which is wider than most system fonts, so text boxes are an upper bound). To repeat: open `site/index.html`, set the viewport width in devtools, and run the expression in the row in the console.

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 labels 12px or more at 360px | Console at 360px: `s=[...document.querySelectorAll('.loop-diagram > svg')].find(e=>getComputedStyle(e).display!='none');k=s.getScreenCTM().a;[s.getAttribute('class'),innerWidth,document.documentElement.scrollWidth,document.querySelector('.loop-diagram').getBoundingClientRect().width,Math.min(...[...s.querySelectorAll('text')].map(t=>k*parseFloat(getComputedStyle(t).fontSize)))]`. Result: `loop-tall`, 360, 360 (no horizontal page scroll), SVG 320×819.2px, smallest text 12.8px (viewBox scale 320/400 = 0.8 × 16 units). Node names 0.8 × 18 = 14.4px. By reading: `site/index.html:119` viewBox, `site/styles.css:34` `.loop-tall .loop-label text { font-size: 16px; }`. Other widths, same expression: 390px → 14px; 760px → 28.8px; 761px (wide drawing) → 12.47px; 320px → 11.2px (below 12px; D1 names 360px). No clipping: content box of the tall drawing is x 18..392, y 12..1016 inside viewBox 0..400, 0..1024. |
| D2 start label on its own arrow | By reading. Wide: arrow `M330 88V228` (`site/index.html:73`, Person bottom to Supervisor top); label `person starts` / `/blt-loop work ID` at x=342, y=150 and 177 (`site/index.html:112-113`), box x 342..530, y 132..182, right of that arrow, between Person (y 16..88) and Supervisor (y 232..304). Tall: arrow `M176 30H18V214H172` (`site/index.html:121`); label at x=28, y=104 and 126 (`site/index.html:158-159`), box x 28..178, y 89..130, right of the arrow's vertical part, in the space between Person (y 12..76) and Supervisor (y 196..260). Designer box is at x 420 (wide) and y 296 (tall), far from the label. |
| D3 questions and decisions to Person | By reading: wide `M210 228V92` and tall `M376 228H392V44H376` have `marker-start` and `marker-end` (`site/index.html:74,122`); the marker has `orient="auto-start-reverse"` (`site/index.html:67`), so there is an arrowhead at Person and one at Supervisor. Visible in a 360px and 1280px screenshot. |
| D4 no label over a box or label | Label boxes from `getBBox()` (viewBox units). Wide: `questions and` 39..198 × 132..155; `decisions` 93..198 × 159..182; `person starts` 342..493 × 132..155; `/blt-loop work ID` 342..530 × 159..182; `up to 3 contract audits` 641..899 × 166..189; `handoffs stay in .blt/docs/` 499..792 × 378..401; `another round, 3 by default` 364..677 × 564..587. Wide boxes: rows y 16..88 (Person only, x 170..370), 232..304 and 428..500. Tall: `person starts` 28..149 × 89..108; `/blt-loop work ID` 28..178 × 111..130; `questions and` 255..382 × 135..154; `decisions` 298..382 × 157..176; `up to 3` / `contract` / `audits` 28..103 × 455..514; `another round,` / `3 by default` 28..164 × 715..754; `handoffs stay in .blt/docs/` 83..317 × 997..1016. Tall boxes: x 176..372, y 12..76, 196..260, then every 104 to 916..980. Console check (0 = no label crosses a `rect` or another label): `s=[...document.querySelectorAll('.loop-diagram > svg')].find(e=>getComputedStyle(e).display!='none');B=e=>{b=e.getBBox();return[b.x,b.y,b.x+b.width,b.y+b.height]};X=(a,b)=>a[0]<b[2]&&b[0]<a[2]&&a[1]<b[3]&&b[1]<a[3];L=[...s.querySelectorAll('.loop-label text')].map(B);R=[...s.querySelectorAll('rect')].map(B);L.filter((a,i)=>R.some(b=>X(a,b))\|\|L.some((b,j)=>j!=i&&X(a,b))).length`. Result: 0 at 360px and at 1280px. A scratch probe also sampled every path point: no path crosses a label, at 320, 360, 390, 760, 761, 1024, 1280 and 1600px. |
| D5 section colour | By reading: `site/styles.css:34` `.loop-section { … background: var(--paper); … }`; `--paper` is `#f5f1e8` (`site/styles.css:1`). `#dfe7f4` and `#b8c5d8` are gone: `grep -c 'dfe7f4\|b8c5d8' site/styles.css` → 0. |
| D6 desktop size | Console at 1280px: `document.querySelector('.loop-diagram').getBoundingClientRect()` → width 1120, height 593.9 (section content width is 1280 − 2×80 = 1120). The wide drawing fills that width; scale 1120/1124 = 0.996; labels 19.9px, node names 21.9px. ViewBox bottom 596; last content (`another round, 3 by default`) ends at 587 (`getBBox()`), so 9 units under it. Tall drawing: viewBox bottom 1024, last content ends at 1016. |
| D7 concise accessible name | By reading: `site/index.html:64` `aria-labelledby="loop-diagram-title"`; `site/index.html:65` title `blt-loop review flow`; no `desc` and no `aria-describedby` (`grep -c '<desc\|aria-describedby' site/index.html` → 0). The long text is only in the figcaption (`site/index.html:63`). With `role="img"` the nested drawings are not read. |
| D8 evidence a reader can repeat | Each row in this table gives a console expression, a `grep` command or the file and line that was read. |
| Contract 1-6, 10 | Not changed in this round: `git diff` of round 02 touches only the figure (`site/index.html:62-171`) and the `.loop-*` CSS. The round 01 lead audit verified them by reading. |
| Contract 7, 8 | Nine node names as SVG `text` in each drawing (`site/index.html:87-107`, `135-155`); main path arrows in order; both return arrows with exact labels (D2, D3, D4 rows). |
| Contract 9 | D1 row; labels and arrows also differ by text and arrowheads, not by colour (all paths use one colour). |
| Contract 11 | `git diff site/ \| grep '^+' \| grep -E '<script\|<img\|<link\|fetch\|@import\|url\(' \| grep -v 'url(#loop-arrow)'` → no output. |
| Contract 12 | D5 and D7 rows; `section`, one `h2`, `figure` with `figcaption`, normal `a` link: by reading `site/index.html:56-184`. |

## Contract notes

None.

## Checks run

- `cargo fmt --check` → exit 0.
- `cargo clippy --all-targets -q -- -D warnings` → exit 0.
- `cargo test -q` → 11 and 210 passed, 0 failed.
- `git diff --check` → exit 0.
- Headless Chromium probe at 320, 360, 390, 760, 761, 1024, 1280 and 1600px: no horizontal page scroll (`scrollWidth` equals `innerWidth`), no label crossing a box, a label or a path. Screenshots at 360px and 1280px looked at. The probe and screenshots were in a scratch directory and are deleted.

## Disputed

None. Note for auditors: the figure is one inline `svg` with two drawings (see Summary). If this is read as two diagrams against the design line "Draw the complete loop as one inline SVG", the person decides.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b85
Branch: b85-show-blt-loop-on-the-billet-site
Fingerprint: HEAD 2ef088d531740822d997899127ce93a817bfcfb2 diff fb501767aecf untracked e69de29bb2d1
Change: 2b0566db2ea36b7bb5292efba94d0501b780eb56
