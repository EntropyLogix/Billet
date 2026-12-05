# Handoff: B90, round 01

## Summary

The `#blt-loop` section is one 850 px column. The figcaption is now a `<desc>` in the diagram. The eyebrow is `blt-loop`. Both install blocks give the blt-loop commands. Every `.code-block` keeps its line breaks and scrolls inside itself. Only `site/index.html` and `site/styles.css` changed.

## Changes

- `site/index.html`: eyebrow `blt-loop`; `<figcaption>` removed; `<desc id="loop-diagram-desc">` with the same words and `aria-describedby` on the outer `<svg>`; the install part of the section has a `.code-block` with two lines; the `#install` block ends with the comment line (`<span class="muted">`) and the three lines.
- `site/styles.css`: `.loop-section > * { max-width: 850px; }`; the 700 px limit moved from `.loop-details` and `.loop-install` to their `p`; figcaption rules removed (both places); `.loop-install-command` rules replaced by `.loop-install .code-block { margin-top: 24px; }`; `.code-block` has `overflow-x: auto` at every width, `.code-block code` has `white-space: pre`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| A1 | `grep -c figcaption site/*` gives 0 for all files. `git diff site/index.html`: the svg has `role="img"`, `aria-labelledby="loop-diagram-title"`, `aria-describedby="loop-diagram-desc"`; `<desc id="loop-diagram-desc">` holds the old figcaption words (only `<code>` tags dropped). `grep -n "3 by default" site/index.html`: line 65 (desc) and the labels at lines 116, 163, 165 (diagram). |
| A2 | `site/index.html:58` is `<p class="eyebrow">blt-loop</p>`; the h2 is unchanged. |
| A3 | Read of `site/styles.css`: `.loop-section > * { max-width: 850px; }` makes the figure, details and install blocks 850 px, on the same left edge (the section padding is unchanged). `.loop-install` no longer has a 700 px limit, so its top border is 850 px. `.loop-details p` and `.loop-install p` are max 700 px; `.loop-lead` stays 620 px; the `.loop-section h2` stays 700 px. `.loop-diagram` is `width: 100%`. Not verified in a browser (none on this machine). |
| A4 | The media rule at 760 px is unchanged for order, `.loop-wide` and `.loop-tall`, `.loop-diagram` aspect ratio. Only the figcaption rule was removed there. |
| A5 | `site/index.html:181-182`: `.code-block` with exactly the two lines, no comment line; eyebrow and requirements line unchanged. |
| A6 | `git diff site/index.html`: after `cargo install --locked blt` and an empty line comes `<span class="muted"># Optional: blt-loop, the review loop</span>` and the two commands. Commands match `loop/README.md` "Install" (requirements, `loop/install.sh`; the clone URL is from the issue text). |
| A7 | `styles.css`: `.code-block { overflow-x: auto }` outside the media rule; `.code-block code { white-space: pre }`. The `overflow-x: auto` also makes a grid item's minimum width 0, so the two-column `#install` grid does not stretch. |
| A8 | Not verified by a render: no browser on this machine. By reading the CSS: the column is 100% of the window minus the section padding (20 px at 760 px and less, 30 px above); the diagram is 100% wide; `.code-block` and `pre` text scroll inside the block, so no line sets the page width. `main { overflow: hidden }` was already there. A person should check 320, 375, 760, 761, 1024, 1440 px. |
| A9 | `git status`: only the two site files changed; no new file, font, script or host. |

## Contract notes

None in the header.

## Checks run

- `cargo fmt --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked`: exit 0

## Disputed

None. The coral box-shadow of `.code-block` (9 px) goes right of the 850 px column; it stays inside the section padding (20 px at narrow widths).

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b90
Branch: b90-fix-the-blt-loop-section-layout-and-add-the-loop-install-step
Fingerprint: HEAD 4324ee00104d13d99aa81845032a76211c39e676 diff 99807cd2120f untracked e69de29bb2d1
Change: 0d6d439aa99cb6eb80a192f2d621c180c980e373
