# Audit: B90, round 01 (lead)

## Verdict

accepted: no findings.

## Code state

`Code:` matches the handoff (HEAD 4324ee00104d13d99aa81845032a76211c39e676 diff 99807cd2120f untracked e69de29bb2d1); checked again after the gates, same result. `git diff HEAD --stat` in the worktree: only `site/index.html` and `site/styles.css`. `main` is now 3 commits past the base (b9bf8cb); `git diff HEAD main --stat -- site` is empty, so the rebase has no site conflict.

## Findings

None.

## Verified claims

Render probe: Playwright (`playwright-core` from a local node_modules) with the cached `chrome-headless-shell` 1243, `file://` load of `site/index.html` from the worktree, viewport 900 px high, widths 320, 375, 760, 761, 1024, 1440. Probe script in a temporary directory outside the repository, deleted at the end.

| Item | Evidence |
| --- | --- |
| A1 | Probe: `#blt-loop figcaption` count 0 at every width; outer `svg.loop-diagram` has `aria-describedby="loop-diagram-desc"` and a direct child `desc#loop-diagram-desc`. `site/index.html:64`: `role="img" aria-labelledby="loop-diagram-title"` kept. Shell: the old figcaption from `main` with tags removed is byte-equal to the new `<desc>` text ("same"). Probe: "3 by default" in `document.body.innerText` is 1 at 761 px and up (wide label, `site/index.html:116`) and 2 at 760 px and less (tall labels, lines 163, 165); the `<desc>` is not in the visible text. |
| A2 | Probe: eyebrow text `blt-loop` at every width. `site/index.html:59`: h2 unchanged. |
| A3 | Probe at 1024 px: diagram, `.loop-details`, `.loop-install` and its code block all 30-880 (850 px); at 1440 px all 160-1010 (850 px), left edge 160 = `.flow-section h2` left edge 160. `.loop-install` border-top 1px, so the border ends at 1010 like the diagram. Paragraphs in `.loop-details` and `.loop-install` 160-860 (700 px); `.loop-lead` 160-780 (620 px). At 761 px the column is 701 px (30-731) and all parts share it. |
| A4 | Probe: at 760, 375, 320 px `.loop-wide` is `none` and `.loop-tall` is `inline`; at 761 px and up the reverse. Diff: the DOM order in the section is unchanged; the media rule lost only the figcaption rule and the duplicate `overflow-x`. |
| A5 | `site/index.html:179-182`: eyebrow and requirements line unchanged, then `<div class="code-block">` with exactly the two lines. Probe: the block is 116 px high = 30 + 2 × 28 + 30, so two lines; `margin-top` 24 px at every width (`.loop-install .code-block` wins over the narrow `.code-block { margin-top: 40px }`). |
| A6 | `site/index.html:199-204`: `cargo install --locked blt`, empty line, `<span class="muted"># Optional: blt-loop, the review loop</span>`, the two commands. Probe: the `#install` block is 480 px high = 60 + 15 × 28, so 15 lines with the empty lines kept. `loop/README.md` "Install" names `loop/install.sh` and the requirements; the clone URL is the one in the issue. |
| A7 | Probe: both `.code-block` have computed `overflow-x: auto` and `code` `white-space: pre` at all six widths. |
| A8 | Probe: `document.documentElement.scrollWidth` equals the window width at all six widths. Every `#blt-loop` and `#install` element is inside the window, except the `code` and `span.muted` inside the two `.code-block`: these are the scroll content of a block with `overflow-x: auto` (A7) and are clipped by it; the blocks themselves are inside the window. |
| A9 | Probe: all requests go to `file://`, no other host. `git diff HEAD --stat`: two changed files, no new file. Texts not named in the contract: diff shows no other text change. |
| Gates | In the worktree: `cargo fmt --check` exit 0; `cargo clippy --locked --all-targets -q -- -D warnings` exit 0; `cargo test --locked -q` exit 0. No test reads `site/` (grep of `tests` and `src` for `site/` and `index.html`: none). |

Mutants: none. All points are layout, text or markup, checked by the render probe and by reading; no test covers `site/`.

Contract notes: the header has no `Contract notes:` IDs; the handoff says none.

## Not verified

- Look in a real desktop and phone browser (fonts of the system, scrollbar look in the code blocks). The headless probe hides scrollbars. A person can confirm by opening the page at 320 px and 1440 px.
