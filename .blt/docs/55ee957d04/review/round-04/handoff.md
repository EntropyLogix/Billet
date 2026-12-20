# Handoff: B206, round 04

## Summary

Fixed D1, D2, and D3 from round-03 decision (`lead-1`, `lead-2`, `lead-3`). No other text, layout, or first-screen change was made.

## Changes

- D1 (`lead-1`, `site/index.html:789-817`): Tracked currently intersecting topic sections in `activeIds` and updated `aria-current="location"` through `updateCurrentNav()`. On entry and exit, the last intersecting topic in document order is marked current; when no topic intersects the active band (`rootMargin: '-20% 0px -65% 0px'`), `aria-current` is cleared from every link. Native topic jumps work with no JS.
- D2 (`lead-2`, `site/index.html:299`): Changed the Loop note to: "Configure roles in `loop.json` and the project mode (`worktree` or `checkout`) in `.blt/config.json`; track progress with `status`, `report`, and `stats`. Only a person runs `accept` (or the navigator under the work contract)."
- D3 (`lead-3`, `site/index.html:82`, `site/styles.css:386`): Restored `id="flow"` on the Billet 4-card `.flow-grid` (`blt add`, `blt claim`, `blt review`, `blt close`) and added `scroll-margin-top: 72px;` to `.flow-grid`. Kept `#billet` on the Billet section and kept all eight topic labels and their order. Only one `id="flow"` exists (checked that Cruise's `.flow-grid` has none).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (`lead-1`): case group = stale `aria-current` on observer exit (return to hero, scroll back across section start) | Playwright Chromium probe on `file:///config/workspace/Billet-b206/site/index.html`: at `1280x800`, `760x900`, and `320x680`, initial load at top has `[]`, scrolling into Billet sets `["#billet"]`, returning to top clears to `[]`. Crossing the Loop lower edge (`290 -> 278 -> 290` at `1280x800`, `325 -> 305 -> 325` at `760x900`, `248 -> 228 -> 248` at `320x680`) yields `#billet`, `#blt-loop`, `#billet`. All 7 adjacent section boundaries at `1280x800` transition forward and back (`allOk: true`). All 8 topic jumps land at `top: 64` and highlight the clicked topic at all three sizes. Zero console/page errors, zero horizontal overflow (`scrollWidth === innerWidth`). |
| D2 (`lead-2`): Loop note names `loop.json` for roles and `.blt/config.json` for project mode | `site/index.html:299` matches `loop/README.md:499-529`. Verified with `blt-loop config --show` in a temporary Git repo (removed after run): mode in `loop.json` prints `Loop mode: not set in .blt/config.json` and `unknown key "mode"`; mode in `.blt/config.json` with `{}` in `loop.json` prints `Loop mode: worktree (.blt/config.json)` and `Problems: none`. |
| D3 (`lead-3`): `#flow` lands at the Billet issue flow, `#billet` stays on the Billet section | `site/index.html:82`, `site/styles.css:386`. Duplicate-ID check returned `[]`. At `1280x800`, `760x900`, and `320x680`, loading `#flow` sets `:target` to `flow` (contains `blt add`, `top: 136`, below nav bottom `51-52 px`, current link `#billet`); loading `#billet` sets `:target` to `billet` (`current: ["#billet"]`). With JS disabled at `1280x800` (after 1500 ms smooth scroll), `#flow` settles at `targetId: "flow", top: 136` and `#billet` settles at `targetId: "billet", top: 64`. Topic labels remain `Billet`, `Loop`, `Navigator`, `Cruise`, `Repositories`, `How to work`, `FAQ`, `Install`. |

## Contract notes

None listed.

## Checks run

- `cargo fmt --check` — passed (exit 0).
- `cargo clippy -q --locked --all-targets -- -D warnings` — passed (exit 0).
- `cargo test -q --locked` — passed: `14 + 0 + 75 + 810 + 23 + 0 + 0 = 922 passed; 0 failed; 1 ignored`.
- Playwright Chromium probes (`1280x800`, `760x900`, `320x680`, plus JS-off `1280x800`) — all passed, zero console or page errors.
- `blt-loop config --show` probe (both cases in temp repo, removed after run) — matched expected output.
- Not verified: live install scripts, hosted links, and browsers other than local Chromium.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b206
Branch: b206-rewrite-the-billet-site-by-topic-with-the-problem-it-solves-at-the-top
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff bb23b7e3974d untracked e69de29bb2d1
