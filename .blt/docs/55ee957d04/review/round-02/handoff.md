# Handoff: B206, round 02

## Summary

Applied all four points of `.blt/docs/55ee957d04/feedback-4.md` directly in `site/index.html` and `site/styles.css`, keeping the accepted first screen and all other sections unchanged.

1. Added Navigator chapters explanation to the `#navigator` intro paragraph.
2. Added the new `#cruise` section directly after `#navigator` (with menu entry, alternating backgrounds, updated eyebrows, 4-step flow, work contract card, no-token engine card, and `blt-loop navigate cruise` callout), removed the Cruise and Work contract cards from `#navigator`, and ended `#navigator` with one sentence linking to `#cruise`.
3. Added the 3-column comparison ("Choose how much you control") at the top of `#cruise` (stacked on phone), with the exact bold phrases, mix-and-change note, and shortened `#how-to-work` step 3 linking to `#compare-ways`.
4. Replaced the Navigator reset cycle with the practical "How to reset well" block (`Save`, `Start a clean session`, `Load and go on`), two choice cards (`navigate load` vs `/blt-loop navigate`), reset tip (including background cruise runs), and agent support/invoke facts.

## Changes

- `site/index.html`:
  - Topic menu updated to 8 entries in order: `Billet`, `Loop`, `Navigator`, `Cruise`, `Repositories`, `How to work`, `FAQ`, `Install`.
  - `#navigator`: added chapters text (one per project area, loads only current chapter, switch any time, search covers all); replaced cycle with "How to reset well" block, two choice cards, tip, and agent/invoke facts; removed Cruise mode and Work contract cards; ended with one sentence linking to `#cruise`.
  - `#cruise`: new section (`04 · Cruise`) with unified intro (`h2`, lead, problem/solution stating it asks about uncovered decisions), 3-column comparison (`#compare-ways`), 4-step flow, work contract card, no-token engine card, and cruise command callout.
  - `#repositories` (`05`, `alt`), `#how-to-work` (`06`, default; shortened step 3 links to `#compare-ways`), `#faq` (`07`, `alt`), `#install` (default).
- `site/styles.css`:
  - Added `.flow-card > strong` matching `.flow-card > code`.
  - Added `.reset-facts`, `.compare-wrap`, `.subhead`, `.compare-grid`, `.compare-card` (with `.is-featured`), `.compare-dl`, and `.compare-note`; stacked `.compare-grid` to 1 column at `max-width: 960px`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Feedback-4 §1: Navigator chapters | `site/index.html` `#navigator` intro paragraph covers chapters (release, promotion, web), loading only current chapter's index and open threads, switching any time, and search across all chapters. Verified visually in `el-nav-1280.png`. |
| Feedback-4 §2: New Cruise section after Navigator, 8-item menu | Playwright DOM check: `navOrder=["Billet","Loop","Navigator","Cruise","Repositories","How to work","FAQ","Install"]`, `sectionIds=["billet","blt-loop","navigator","cruise","repositories","how-to-work","faq","install"]`. Verified `#navigator` has no Cruise/Work contract cards and ends with a sentence linking to `#cruise`. Verified `#cruise` has problem, decisions-only limit (asks the rest), 4-step flow, work contract, no-token engine, and `blt-loop navigate cruise` callout. |
| Feedback-4 §3: Three-way comparison and How to work step 3 | `site/index.html` `#compare-ways` has 3 columns (By hand, Work, Navigator and cruise) with exact bold phrases, mix-and-change note, and stacks cleanly at 760 and 320 px (`el-cruise-1280.png`, `el-cruise-760.png`, `el-cruise-320.png`). `#how-to-work` step 3 is shortened and links to `#compare-ways` (`el-how-1280.png`). |
| Feedback-4 §4: How to reset well block and facts | `site/index.html` `#navigator` has 3 steps ("save the state, I will reset", clean session, `/blt-loop navigate load`), two choice cards (`navigate load` vs `/blt-loop navigate`), reset tip (cruise continues in background), and `save` facts (Claude Code, Codex, Antigravity `agy`; open thread fallback; independent of `"invoke"`). |
| Facts verified against `main` | Verified `loop/README.md` (Supervisor and Navigator sections, lines 729-1050: chapters, `use`, `find`, `save`/`load`, `cruise`, `--profile`, `--rounds`, `--allow-peak`, `cruise stop`, `peak_hours`, 9-point work contract) and `grep -rn "invoke" src/loop/navigate*` (0 matches). |
| First screen unchanged (1280x800, no scroll) | Playwright at 1280x800: `ctaBottom=718`, `heroFeatures=5`, `scrollWidth=1280`. Inspected `hero-1280.png`. |
| Overflow and 8-item menu at 320, 760, 1280 px | Playwright: 1280 (`scrollWidth=1280`, `navOverflow=false`, `h=8872`), 760 (`scrollWidth=760`, `navOverflow=false`, `h=11788`), 320 (`scrollWidth=320`, `navOverflow=true` inside `.topic-nav-inner`, `navScrollW=667`, `h=17033`). Inspected `el-navstrip-760.png` and `el-navstrip-320.png`. |
| No single-word `h2` orphan at 1280 px | Playwright range rect check: all 8 `h2` headings fit on 1 line at 1280 and 760 px. |
| Card `code` block vs inline | Playwright computed style: 7/7 `.flow-card > code, .first-step-card > code` are `block`; 52/52 inline `<code>` inside card/reset/compare text are `inline`. |
| JS on interactions and JS off readability | Playwright JS-on: ArrowRight/Home/End switch tabs (`winSelected=true`, `unixHidden=true`, `unixSelected=true`, `endWinSelected=true`); scroll spy sets `aria-current="location"` to `Cruise`. Playwright JS-off (1280): `scrollWidth=1280`, `osPanelsVisible=2`, `tablistDisplay=none`, `copyBtnDisplay=none`, `h=9075`. Console/page errors: 0. |
| No long dashes or mockup artifacts | Python scan on `site/index.html` and `site/styles.css`: 0 matches for `—`, `–`, `mockup-bar`, `mockup-stage`, `README.md#navigator`, `Mockup preview`. |
| Person review of live `site/index.html` | Not verified (person reviews round 02 `site/index.html` next). |

## Contract notes

No `Contract notes:` header was present. All four points of `.blt/docs/55ee957d04/feedback-4.md` are done (including point 4, how to reset well).

## Checks run

- `python3` forbidden-string scan (`—`, `–`, `mockup-bar`, `mockup-stage`, `README.md#navigator`, `Mockup preview`) on `site/index.html` and `site/styles.css`: exit 0, 0 matches.
- Playwright checks and screenshots (`/config/workspace/EntropyFX-b221-1.2.3/node_modules/playwright`, temp dir outside repo removed after inspection): exit 0, 0 errors. Inspected `hero-1280.png`, `el-nav-1280.png`, `el-cruise-1280.png`, `el-how-1280.png`, `el-navstrip-760.png`, `el-cruise-760.png`, `el-navstrip-320.png`, and `el-cruise-320.png`.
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
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff 32d4d6596a01 untracked e69de29bb2d1
