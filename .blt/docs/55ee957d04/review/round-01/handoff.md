# Handoff: B206, round 01

## Summary

Built `site/index.html` and `site/styles.css` from the accepted `.blt/docs/55ee957d04/mockup.html` (pass 3), with no mockup preview bar and with all three text edits from the 2026-12-20 navigator note:

1. Removed all long dashes (`—`, `–`) from running text in `site/index.html` and `<title>`/`og:title`, replacing them with commas, colons, or new sentences.
2. Split the `#navigator` intro into two short `<p class="section-problem">` paragraphs (problem first, then solution).
3. Reworded the FAQ "What tools does blt-loop require?" answer so `gh` is clearly needed only if you use `receive` or `contribute`.

Moved the stylesheet into `site/styles.css` (linked from `site/index.html`), kept the existing site `<head>` metadata (canonical URL, favicons, OG/Twitter tags), and added a `.catch` handler on `navigator.clipboard.writeText` so the selection fallback runs when clipboard write rejects as well as when unavailable.

## Changes

- `site/index.html`: rewritten by topic (`Billet`, `Loop`, `Navigator`, `Repositories`, `How to work`, `FAQ`, `Install`) with sticky topic jump menu, ARIA OS install tabs, copy buttons with selection fallback, progressive-enhancement `<details>` blocks, accessible inline SVGs (wide and tall), no mockup preview bar, and the 3 navigator text edits.
- `site/styles.css`: updated with the pass-3 design tokens (WCAG AA secondary text colors), sticky topic bar, card/flow/cycle/diagram/tab/details styles, `text-wrap: balance` on headings and `text-wrap: pretty` on running text, direct-child card code rules (`.flow-card > code`, `.first-step-card > code`), responsive breakpoints, and no mockup preview bar styles or comments.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. First screen (1280x800, no scroll, exact order and text) | Playwright at 1280x800: `ctaBottom=718`, `secBottom=709`, `featureCount=5`, `scrollWidth=1280 <= 1280`; inspected hero screenshot. |
| 2. Topic menu and section order | Playwright DOM check: `["Billet","Loop","Navigator","Repositories","How to work","FAQ","Install"]` matching `["billet","blt-loop","navigator","repositories","how-to-work","faq","install"]`. |
| 2. Unified intro pattern (`h2`, `.section-lead`, `.section-problem`) | Playwright check passed for `#billet`, `#blt-loop`, `#navigator` (2 `.section-problem` paragraphs), and `#repositories`. |
| 2. Loop one-agent note and folded 2-col table | Playwright check: `<details>` summary `How to call it in your agent`, headers `["Agent","What to type"]`, 6 rows. |
| 2. Navigator content and no `README.md#navigator` link | Playwright check: 0 links matching `README.md#navigator`; 2-paragraph problem/solution intro, 3-step cycle, Cruise mode, and Work contract present; inspected screenshot. |
| 2. How to work and Install plain-words notes | Verified directly under `#how-to-work` heading (`.plain-words-note`) and under `Three first steps` in `#install` (`.first-steps-note`). |
| 2. FAQ duplicate issue numbers & shortened edit answer | Verified in `site/index.html` `#faq`; facts match `README.md:280-306` (`5a3f35c9e1`, `blt check`, `blt list`, `blt ready`, `blt update KEY --number N`) and `loop/README.md:712-725` (`sync`, `contribute`, `receive`). |
| 3. Install tabs, `gh` note, first steps, folded Homebrew/Cargo | Playwright JS-on: ArrowRight/Left/Home/End switch `aria-selected` and panel visibility; mocked clipboard writes exact Unix command and sets `Copied`; rejected write falls back to selection and sets `Selected`. Playwright JS-off: both OS panels visible, tablist and copy buttons hidden, `scrollWidth=1280 <= 1280`; inspected screenshot. |
| 4. Facts checked against `main` | Verified `Cargo.toml` (`rust-version = "1.89"`, bins `blt` and `blt-loop`, no skill), `install.sh` (`--no-loop`, `--alias`), `install.ps1` (`-NoLoop`, `-Alias`, `%LOCALAPPDATA%\Programs\blt`), `loop/install.sh` (`cargo install --path . --locked`, `gh` message), `packaging/homebrew/formula.sh` (`share/blt/loop/install.sh`), `loop/SKILL.md` (all 6 agent prefixes), `README.md` (`blt init --no-hooks`, `blt remember`/`recall`/`forget`/`start`, `blt mcp`, `BLT_DIR`, `blt check`, statuses, `5a3f35c9e1`, `blt update KEY --number N`), and `loop/README.md` (`#gate`, `#work-in-a-fork`, `#issue-numbers-in-a-fork`, `navigate save`/`load`/`cruise`, `peak_hours`, 9-point work contract, number hold). |
| 5. Responsive overflow (320, 760, 1280 px) | Playwright: 1280 (`1280 <= 1280`, `h=7499`), 760 (`760 <= 760`, `h=9577`), 320 (`320 <= 320`, `h=13635`). |
| 5. No single-word `h2` orphan at 1280 px | Playwright range rect check: all 7 `h2` headings fit on 1 line at 1280 px. |
| 5. Card `code` block vs inline | Playwright computed display check: all 7 `.flow-card > code, .first-step-card > code` are `block`; all 38 `.flow-card p code, .first-step-card p code, .info-card p code, .cycle-step p code` are `inline`. |
| 5. Inline SVG labels fit without overlap | Playwright `getBBox()` passed all wide SVGs; tall Loop rotated label verified with `getBoundingClientRect()` (`textLeft=33.66 > svgLeft=31`, `textRight=47.66 < rectLeft=82.60`) and inspected visually at 320 px; inspected wide Loop and Fork SVG screenshots at 1280 px. |
| 5. Active topic highlighting follows scroll | Playwright scroll check: `IntersectionObserver` sets `aria-current="location"` on `#navigator` when centered and `#install` at bottom. |
| 5. Contrast tokens | Preserved exact WCAG AA token values from `.blt/docs/55ee957d04/design.md` in `site/styles.css`. |
| 5. No long dashes, mockup bar, or console errors | Python scan on `site/index.html` and `site/styles.css`: 0 matches for `—`, `–`, `mockup-bar`, `mockup-stage`, `README.md#navigator`, `Mockup preview`. Playwright console/page errors: 0. |
| Person review of live `site/index.html` | Not verified (mockup and first screen accepted on 2026-12-20; person reviews `site/index.html` next). |

## Contract notes

No `Contract notes:` header was present. All three edits from the 2026-12-20 navigator note are done:

- No long dashes in running text: done (0 matches in `site/index.html` and `site/styles.css`).
- Navigator intro as two short paragraphs (problem, then solution): done (`#navigator` has two `<p class="section-problem">` elements).
- FAQ on tools says `gh` is needed only if you use `receive` or `contribute`: done.

## Checks run

- `python3` forbidden-string scan (`—`, `–`, `mockup-bar`, `mockup-stage`, `README.md#navigator`, `Mockup preview`) on `site/index.html` and `site/styles.css`: exit 0, 0 matches.
- Playwright verification (headless Chromium, `/config/workspace/EntropyFX-b221-1.2.3/node_modules/playwright`, screenshots outside repo and removed after inspection): all DOM, overflow, `h2`, card-code, SVG, tab keyboard, clipboard copy/reject-fallback, scroll-spy, and JS-off checks passed; only the raw `getBBox()` check flagged the rotated mobile SVG label, which was verified non-overlapping via `getBoundingClientRect()` and screenshot inspection.
- `cargo fmt --check`: exit 0.
- `cargo clippy -q --locked --all-targets -- -D warnings`: exit 0.
- `cargo test -q --locked`: exit 0 (14 + 0 + 75 + 810 + 23 passed, 1 ignored, 0 failed).
- `cargo run -q --locked -- check`: exit 0 (`registry is clean`).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b206
Branch: b206-rewrite-the-billet-site-by-topic-with-the-problem-it-solves-at-the-top
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff 77d4af277751 untracked e69de29bb2d1
