# Handoff: B206, round 05

## Summary

Changed `.command-callout` shadow in `site/styles.css` to `box-shadow: 4px 4px 0 var(--line);` per `.blt/docs/55ee957d04/feedback-6.md`. Kept its border, the featured comparison column blue shadow, and all round-04 changes.

## Changes

- `site/styles.css:666`: Changed `.command-callout` `box-shadow` from `5px 5px 0 var(--blue)` to `4px 4px 0 var(--line)`. Kept `border: 2px solid var(--ink)` (`site/styles.css:663`). Kept `.compare-card.is-featured` `box-shadow: 5px 5px 0 var(--blue)` (`site/styles.css:577`) and `border-color: var(--blue)` (`site/styles.css:576`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `.command-callout` shadow and border (all 3 callouts: `#blt-loop`, `#navigator`, `#cruise`) | `site/styles.css:660-668`. Playwright Chromium probe on `file:///config/workspace/Billet-b206/site/index.html` at `1280x800` and `320x680`: all 3 callouts reported `boxShadow: "rgb(212, 206, 193) 4px 4px 0px 0px"` and `border: "2px solid rgb(23, 32, 39)"`. Inspected cropped screenshots of all 3 callouts at both `1280x800` and `320x680` (deleted after inspection). `scrollWidth === innerWidth` at both sizes; zero console or page errors. |
| Featured comparison column shadow kept | `site/styles.css:574-578`. Same Playwright probe reported `boxShadow: "rgb(47, 98, 229) 5px 5px 0px 0px"` and `border: "2px solid rgb(47, 98, 229)"` at both `1280x800` and `320x680`. Inspected screenshot at `1280x800` (deleted after inspection). |
| Round-04 fixes kept | Only `site/styles.css:666` changed in round 05; `site/index.html` was not edited. |

## Contract notes

None listed.

## Checks run

- `cargo fmt --check` — passed (exit 0).
- `cargo clippy -q --locked --all-targets -- -D warnings` — passed (exit 0).
- `cargo test -q --locked` — passed: `14 + 0 + 75 + 810 + 23 + 0 + 0 = 922 passed; 0 failed; 1 ignored` (exit 0).
- Playwright Chromium check (`1280x800` and `320x680`, computed styles + visual screenshot check of all 3 callouts and `.compare-card.is-featured`) — passed, zero console or page errors, zero horizontal overflow. Temporary screenshots deleted after inspection.
- `git status -s` — only `M site/index.html` and `M site/styles.css` modified; no untracked files.
- Not verified: browsers other than local Chromium.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b206
Branch: b206-rewrite-the-billet-site-by-topic-with-the-problem-it-solves-at-the-top
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff 45efd746838f untracked e69de29bb2d1
