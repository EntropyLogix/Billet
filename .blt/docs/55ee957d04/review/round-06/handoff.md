# Handoff: B206, round 06

## Summary

Applied the calmer styles from `.blt/docs/55ee957d04/calm.css` into the existing rules of `site/styles.css` (no appended override block, no `!important`), updated the four SVG arrow markers in `site/index.html`, and removed unused CSS variables and dead overrides per `.blt/docs/55ee957d04/feedback-7.md`. No texts, order, layout, or main heading changed.

## Changes

- `site/styles.css`:
  - Updated `:root` tokens: `--blue: #3f63b5`, `--blue-text: #34539c`, added `--edge: #b9b3a6` and `--tint: #eef1f8`. Removed unused `--code-bg`, `--code-fg`, and `--code-muted`.
  - Added inline `code` rule (`p code, li code, .compare-dl dd code, .note-line code, .reset-facts code`) after `code` with `color: #37434c`, `font-weight: 500`, `background: rgba(23, 32, 39, 0.055)`, `border-radius: 3px`, `padding: 1px 4px`, plus `.hero code { background: none; padding: 0; }` and `.command-callout .cmd` / `.command-callout .cmd code` reset (`background: none`, `padding: 0`, `font-weight: 700`, `color: var(--ink)`). Removed now-redundant per-section `code` color/weight rules (`.plain-words-note code`, `.first-steps-note code`, `.flow-card p code`, `.info-card p code`, `.cycle-step p code`, `.reset-facts code`, `.note-line code`, `.step-item code`, `details.faq-item code`, `.install-note code`, `.first-step-card p code`, and `font-weight: 600` on `.compare-dl dd code`).
  - Updated existing rules to match `calm.css`: `.text-link`, `.flow-grid`, `.status-pill`, `.cycle-step`, `.compare-card`, `.compare-card.is-featured` (removed blue shadow, added `background: var(--tint)`), `details.inline-fold`, `.command-callout` (replaced round-05 shadow with `border: 1px solid var(--edge); border-left: 4px solid var(--blue);`, no shadow), `.d-node rect`, `.d-node text`, `.d-path path` (`stroke: #8296c6; stroke-width: 1.75;`), `.step-num`, `.faq-list`, `.os-tablist`, `.os-tab` (including removing overridden `padding: 9px 12px` inside `@media (max-width: 480px)`), `.os-tab:hover`, `.os-tab[aria-selected="true"]`, `.code-wrap` (light card style, no shadow; removed redundant `.js .os-panel .code-wrap`), `.copy-btn`, `.copy-btn:hover`, `.install-summary`, `details.other-ways`, and added `.alt-method { border: 1px solid var(--line); }`. Kept `.alt-method .code-wrap { box-shadow: 4px 4px 0 var(--ink); }` and `.topic-section h2` `letter-spacing: -0.025em` to match the trial.
  - Added `@media (min-width: 700px) { p code, li code, dd code { white-space: nowrap; } }`.
- `site/index.html`:
  - Updated all four SVG arrow markers (`#arr-w`, `#arr-t`, `#farr-w`, `#farr-t`) from `markerWidth="6" markerHeight="6"` and `fill="#2f62e5"` to `markerWidth="5" markerHeight="5"` and `fill="#8296c6"`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Calmer styles in existing rules, no override block, no `!important` | `grep -n '!important\|#2f62e5\|#2149b8\|--code-' site/styles.css site/index.html` returned no matches. |
| Four SVG arrow markers updated | `site/index.html` lines 146–147, 218–219, 444–445, 478–479 (`markerWidth="5" markerHeight="5"`, `fill="#8296c6"`). |
| Unused CSS variables removed | Python variable scan on `site/styles.css`: `Unused CSS vars: []`. Omitted dead `.lead code` selector (no `.lead` class in `site/index.html`). |
| Match trial `/config/workspace/Billet/tmp/b206-trial/index.html` at 1280, 760, 320 px | Playwright Chromium comparison (closed and all `<details>` open): `1280px` (`sw=1280/1280`, `h=8886`), `760px` (`sw=760/760`, `h=11780`), `320px` (`sw=320/320`, `h=17133`) — all `closedSame=true`, `openSame=true`, `styleDiffs=0/817`, zero console/page errors. First run caught `.os-tab` padding at `320px` inside `@media (max-width: 480px)`; fixed and re-verified byte-identical. |
| Contrast >= 4.5:1 (inline code, links, tabs, Copy button) | Playwright contrast audit across 255 elements (inline code, `.hero code`, `.text-link`, `.os-tab` active/inactive, `.copy-btn`, `.button`, `.code-wrap pre`, `.command-callout .cmd code`, `.step-num`, `.status-pill`, `.nav-install`, `footer a`): `min=5.73:1` (`.copy-btn "Copy"`), `0` below `4.5:1`. `.copy-btn:hover` contrast: `7.33:1`. |
| Visible keyboard focus | Playwright check: real `Tab` from `#tab-unix` focused `.copy-btn` with `:focus-visible` `true` and `outline: 3px solid rgb(63, 99, 181)`. Programmatic focus on `.os-tab[aria-selected="true"]`, `.copy-btn`, `.text-link`, and `details.faq-item summary` all matched `:focus-visible` with `3px solid rgb(63, 99, 181)`. |
| No horizontal overflow | `scrollWidth === innerWidth` at `1280`, `760`, and `320 px`. |
| Visual screenshot inspection | Inspected `install-1280.png`, `install-320.png`, `compare-1280.png`, `diagram-1280.png`, and `callout-1280.png` (saved under `/config/workspace/Billet/tmp/b206-r6-check/`, deleted after inspection). |

## Contract notes

None listed.

## Checks run

- `cargo fmt --check` — passed (exit 0).
- `cargo clippy -q --locked --all-targets -- -D warnings` — passed (exit 0).
- `cargo test -q --locked` — passed: `14 + 0 + 75 + 810 + 23 + 0 + 0 = 922 passed; 0 failed; 1 ignored` (exit 0).
- Playwright Chromium comparison, contrast, focus, and overflow checks — passed, zero errors. Temporary files deleted.
- `git status -s` — only `M site/index.html` and `M site/styles.css`; no untracked files.
- Not verified: browsers other than local Chromium.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b206
Branch: b206-rewrite-the-billet-site-by-topic-with-the-problem-it-solves-at-the-top
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff 70ad923b07f8 untracked e69de29bb2d1
