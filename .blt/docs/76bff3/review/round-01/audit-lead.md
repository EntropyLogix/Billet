# Audit: B85, round 01 (lead)

## Verdict

changes needed: 5 P2 findings and 3 P3 findings. The text, metadata, links
and static page are correct; the diagram and the section colours break
points 7, 8, 9 and 12 and the design.

## Code state

`blt-loop audit B85` and `blt-loop status B85`: `Code: matches the handoff
(HEAD 2ef088d diff 0b163867aa3f untracked e69de29bb2d1)`. Base is
`2ef088d` (`git merge-base HEAD main`); the work is not committed:
`site/index.html` and `site/styles.css` changed, no new files.

## Findings

### lead-1 (P2) Diagram labels are too small to read on a phone

- Where: `site/index.html:64` (`viewBox="0 0 640 1250"`), `site/styles.css:34` (`.loop-node text` 20px, `.loop-label text` 17px), `site/styles.css:37`.
- Problem: SVG font sizes are in viewBox units. At a 360px viewport the section has 20px padding on each side, so the SVG is 320px wide and the scale is 320/640 = 0.5. Arrow labels render at 8.5px and node names at 10px (390px viewport: 9.3px and 10.9px). Point 9 says the diagram is readable on a phone; the design says the section must not need pinch-zoom to read its labels.
- Reproduce: read the CSS and viewBox above; compute width 360 − 2×20 = 320, 17 × 320/640 = 8.5.
- Expected: at a 360px viewport every SVG label renders at 12px or more, with no horizontal page scroll and no clipping.

### lead-2 (P2) The label "person starts /blt-loop work ID" is not on a person-to-supervisor action

- Where: `site/index.html:108-109` (text at x=24, y=232 and y=250); `site/index.html:73` (main Person→Supervisor arrow, no label); `site/index.html:81` (side arrow, labelled `questions and decisions`).
- Problem: the label sits below the Supervisor box (box ends at y=198) and next to the Designer box (starts at y=250, x=160; the label ends at about x=150-157). It is not next to either Person→Supervisor arrow (y 88-128 and the side path ending at y=163). The design says: "A separate person-to-supervisor action is labelled `person starts /blt-loop work ID`". Point 7 asks the diagram to show that the person starts the command.
- Reproduce: read the coordinates above; text extents estimated with Arial metrics (probe script, 17px: x 24..157, y 238..254).
- Expected: the label is placed on, and only on, a Person→Supervisor arrow that is separate from the `questions and decisions` connection.

### lead-3 (P2) "questions and decisions" does not go to the person

- Where: `site/index.html:81` (`M170 58H74V163H160`, `marker-end` only, from Person to Supervisor), `site/index.html:107`.
- Problem: the only labelled person connection has one arrowhead, at Supervisor. Point 7 says the diagram shows "questions and decisions to the person"; the section text says the supervisor asks the person. The diagram shows nothing that goes from Supervisor to Person.
- Reproduce: read the path; the group at `site/index.html:72` sets only `marker-end`.
- Expected: the `questions and decisions` connection shows a direction from Supervisor to Person (both directions is fine).

### lead-4 (P2) The label "another round, 3 by default" is drawn over the Auditors box

- Where: `site/index.html:111` (x=82, y=710); Auditors box `x=160 y=690 width=320 height=58`.
- Problem: the label (17px, about x 82..285-301, y 698..714 by Arial metrics) is inside the y range of the Auditors box and crosses its left edge at x=160; the label group is drawn after the nodes, so the text covers the box border and touches the `Auditors` text (about x 279..361, y 712..730). The return label of point 8 is hard to read and reads as part of the Auditors box.
- Reproduce: probe script with Arial metrics; overlap check against all nine `rect` elements reports only this label (y=690 rect).
- Expected: no label crosses a node box or another label; the label sits next to the Lead→Developer return path.

### lead-5 (P2) Section colour is not from the design, and its text contrast is below 4.5:1

- Where: `site/styles.css:34` (`.loop-section { … background: #dfe7f4; }`).
- Problem: the design says "Place a full-width section with the current page's paper and muted-panel colours" (`--paper` #f5f1e8, panel #e9e4d9). `#dfe7f4` is a new colour. On it, `--muted` #647078 has 4.09:1 and `--blue` #2f62e5 (eyebrow, 12px) has 4.22:1, below WCAG AA 4.5:1 for normal text. The muted text is the lead (18px regular), figcaption (15px, 14px on phone), details (16px) and install body. Point 12 asks for sufficient contrast. On `--paper` the same colours give 4.51:1 and 4.66:1.
- Reproduce: WCAG contrast formula in a probe (`python3`), values above.
- Expected: the section uses a page colour named in the design, and every text in the section has at least 4.5:1 contrast with its background.

### lead-6 (P3) On desktop the drawing is a 640px column 1250px high with empty space at the bottom

- Where: `site/styles.css:34` (`.loop-figure svg { width: 100%; height: auto; max-height: 1250px; }`), `site/index.html:64`.
- Problem: at 1280px the SVG box is 1120×2187, cut to 1250 by `max-height`; with the default `preserveAspectRatio` the drawing is 640×1250, centred, so it fills 57% of the width the design calls full width. The last content (`handoffs stay in .blt/docs/`, y=1080) ends near y=1085, so about 165 units at the bottom are empty.
- Reproduce: compute from the CSS and viewBox above.
- Expected: the viewBox ends near the last content, and on desktop the diagram is not taller than needed and uses the section width as the design says.

### lead-7 (P3) The SVG accessible name is not concise

- Where: `site/index.html:64` (`aria-labelledby="loop-diagram-title loop-diagram-description"`), `site/index.html:63`, `site/index.html:66`.
- Problem: the name is the title plus the whole description. The design asks for "a concise accessible name and a descriptive text alternative". The figcaption repeats the same text, so a screen reader reads it twice.
- Reproduce: read the attributes above.
- Expected: the accessible name is the title only; the long text is the description (for example through `aria-describedby`) or the figcaption, not read twice.

### lead-8 (P3) The handoff evidence names a check that is not in the repository

- Where: `handoff.md`, Evidence rows 1-8, 10, 11 and Checks run: "Site contract check … `site contract checks passed`".
- Problem: no file or command for this check is in the diff or the repository (`git status --short` shows only the two site files; `grep -rln site/ tests src .github` finds only `pages.yml`). The claims cannot be run again. I confirmed the text claims by reading the HTML (see Verified claims).
- Reproduce: `git -C /config/workspace/Billet-b85 status --short`.
- Expected: each evidence row names a command a reader can run, or says it was checked by reading.

## Verified claims

- 1 Metadata: `site/index.html:6-8,14` match the four exact values of the contract and design (read).
- 2 Hero: `site/index.html:30` is the exact design text (read).
- 3 Section: `id="blt-loop"`, one `h2` "Review loop for coding agents", lead text exact (read). Eyebrow repeats the heading, as the design mock-up shows.
- 4 Command `/blt-loop work ID` in a `code` element (read).
- 5 Agent line exact (read); facts match `loop/README.md:31-32,134`.
- 6 Files line exact (read).
- 7 All nine node names are real SVG `text` (read). Main path arrows connect each box in order (read coordinates). Failures: lead-2, lead-3.
- 8 Return paths go from Contract audit to Designer and Architect and from Lead to Developer, labels exact (read). Failure: lead-4.
- 9 No horizontal overflow: no fixed widths, SVG `width: 100%`, code strings fit 320px (read). Failure: lead-1.
- 10 Link to `https://github.com/EntropyLogix/Billet/blob/main/loop/README.md`, install label, requirements and Windows note exact; `loop/install.sh` exists; requirements match `loop/README.md:357-359` (read, `ls`).
- 11 `grep` for `<script`, `<img`, `<link`, `fetch`, `@import`, `url(` finds only the old canonical and stylesheet links and the local marker `url(#loop-arrow)`.
- 12 Semantic `section`, `h2`, `figure` with `figcaption`, SVG `title` and `desc` with both loops and limits, normal `a` with default focus outline (no focus style removed in `styles.css`). Failures: lead-5, lead-7.
- Gates in the worktree: `cargo fmt --check` exit 0; `cargo clippy --all-targets -- -D warnings` exit 0; `cargo test`: 11 and 210 passed, 0 failed.
- Mutants: none. Every point is page text, markup or layout, checked by reading and probes; the repository has no site tests to run.

## Not verified

- Real browser rendering: headless Chromium in `~/.cache/ms-playwright` fails (`libnspr4.so` missing), and no other renderer is installed. Text extents in lead-2 and lead-4 are estimates from Arial regular and bold metrics; system fonts differ a little. A screenshot at 360px and 1280px width would confirm them.
- Pages deploy: `.github/workflows/pages.yml` runs on push to `main` for `site/**`; not run.
