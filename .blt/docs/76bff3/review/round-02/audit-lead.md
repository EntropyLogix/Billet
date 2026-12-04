# Audit: B85, round 02 (lead)

## Verdict

accepted (no findings)

## Code state

`Code:` from blt-loop: matches the handoff (HEAD 2ef088d531740822d997899127ce93a817bfcfb2 diff fb501767aecf untracked e69de29bb2d1). `git status --short` in the worktree: only `site/index.html` and `site/styles.css` changed. The diff against `main` also shows `.blt/open/677ee1.md` and `.blt/open/9e44f8.md`; these are issues added on `main` after the branch base 2ef088d, not work of this branch.

## Findings

None.

## Verified claims

Browser: Chrome headless shell 1243 (Playwright), driven by a scratch CDP script; viewport widths 320, 360, 390, 760, 761, 1024, 1280, 1600 (`mobile` on under 800). For each width the script found the shown drawing, the smallest rendered SVG text (screen CTM × font size), label boxes (`getBBox`) against every `rect` and every other label, node text inside its `rect`, content inside the viewBox, and path points (every 1 unit) inside a label or inside a box (2-unit inset).

| Point | Evidence |
| --- | --- |
| D1, contract 9 | 360px: `loop-tall`, `scrollWidth` 360 = `innerWidth`, figure 320×819, smallest text 12.8px. 390px → 14px; 761px (`loop-wide`) → 12.47px; 320px → 11.2px (D1 names 360px). No horizontal page scroll at any width (at 1024–1600 `scrollWidth` is `innerWidth` minus the 15px scrollbar). No content outside the viewBox. |
| D2, contract 7 | Screenshot 1280 and 360: `person starts /blt-loop work ID` is next to its own Person→Supervisor arrow (`site/index.html:73,112-113`; `121,158-159`), not near Designer. |
| D3, contract 7 | Screenshots: `questions and decisions` arrow has arrowheads at Person and at Supervisor (`marker-start` + `orient="auto-start-reverse"`, `site/index.html:67,74,122`). |
| D4, contract 8 | Probe: no label crosses a `rect` or another label, and no path point is inside a label or inside a box, at all 8 widths. Node text stays inside its box. Labels `up to 3 contract audits` and `another round, 3 by default` are exact (wide `site/index.html:114,116`); tall splits them over lines. |
| D5 | `site/styles.css:34` `.loop-section` background `var(--paper)`; node fill `#fffdf8`, command background `#e9e4d9`. |
| D6 | 1280px and 1600px: figure 1120×594, the section content width. Wide viewBox bottom 596, last label ends at 587 (handoff `getBBox`; probe: no content outside the viewBox). |
| D7 | CDP `Accessibility.getFullAXTree`: SVG is `image` with name `blt-loop review flow`. No `desc`, no `aria-describedby` (read `site/index.html:64-65`). |
| D8 | Each handoff evidence row gives a console expression, a `grep`, or the file:line read. I ran them through the probe above. |
| Contract 1 | Read `site/index.html:6-14`: title, description, og:title and og:description have the design text. |
| Contract 2 | `site/index.html:30` hero lead: "issue tracker and review loop". |
| Contract 3-6 | Read `site/index.html:56-178`: `section#blt-loop`, eyebrow and `h2` "Review loop for coding agents", lead text, `code` `/blt-loop work ID`, agent line with Claude Code, Codex, Devin, Antigravity and profile, files line with `.blt/docs/`. Section background spans the page width (screenshots). |
| Contract 7 | Nine node names as SVG `text` in both drawings; main path Person → Supervisor → Designer → Architect → Contract audit → Developer → Auditors → Lead → Closer (screenshots). |
| Contract 10 | `site/index.html:174-183`: link `Read loop/README.md` to `https://github.com/EntropyLogix/Billet/blob/main/loop/README.md` (same tab), eyebrow `Install blt-loop`, requirements and Windows text exact, `code` `loop/install.sh`. |
| Contract 11 | CDP `Network` log while loading the page: only `site/index.html` and `site/styles.css`, both `file://`. No `script`, `img`, new `link` or `url(` other than `url(#loop-arrow)` in the diff. |
| Contract 12 | AX tree: headings `h1`, `h2` "Review loop for coding agents"; link `Read loop/README.md` is a normal `a` (focusable). The figcaption text has both return loops, their limits, the person connection and the `work` command. Arrows differ by arrowheads and labels; all paths have one colour. Contrast: the person decided in round 01 that the existing page level is enough. |
| Gates | In the worktree: `cargo fmt --check` exit 0; `cargo clippy --all-targets -q -- -D warnings` exit 0; `cargo test -q` 11 + 210 passed, 0 failed; `git diff --check` exit 0. |

Mutants: none. All points are HTML text, markup and CSS; there is no product code or test for them, and the probe checks them.

## Not verified

- The figure has no computed accessible name in this Chrome (`Accessibility.getFullAXTree`: `figure` name "", sources `aria-labelledby`, `aria-label`, `title`; figcaption not used). The figcaption is plain text just before the SVG in reading order, so a screen reader reads it; round 01 D7 allows the long text in the figcaption. A test with a real screen reader (NVDA, VoiceOver) would confirm how it is read.
- Other browsers (Firefox, Safari): `aspect-ratio` on the outer `svg` and `display` on the nested `svg` were seen only in Chrome. Opening the page in them at 360px and 1280px would confirm it.
- Fonts: only DejaVu Sans in this machine. Wider fonts were not tried; DejaVu Sans is already wide.
- Handoff "Disputed": one inline `svg` with two drawings (wide, tall), one shown by CSS. I read it as one inline SVG that reflows through CSS, as the design allows; the person decides.
