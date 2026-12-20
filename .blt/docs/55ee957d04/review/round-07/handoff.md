# Handoff: B206, round 07

## Summary

Fixed D1 and D2 from round 06 using `.blt/docs/55ee957d04/feedback-8.md`. No other text, layout, or style changed.

## Changes

- D1 (`lead-1`): Changed `.code-wrap` in `site/styles.css` from absolute positioning to a flex container (`display: flex; align-items: center; gap: 12px`). Gave `pre` `flex: 1 1 auto; min-width: 0; overflow-x: auto` and `.js .code-wrap pre:not(.no-copy)` `padding-right: 0`, and gave `.copy-btn` `flex: 0 0 auto; white-space: nowrap; margin: 12px 12px 12px 0`. At `max-width: 760px`, switched `.code-wrap` to `flex-direction: column; align-items: stretch; gap: 0`, put `.copy-btn` in its own top-right row (`order: -1; align-self: flex-end; margin: 8px 8px 0`), and set `.js .code-wrap pre:not(.no-copy)` to `padding-top: 8px; padding-right: 14px`.
- D2 (`lead-2`): Replaced `#8296c6` with `#778cbf` on `.d-path path` in `site/styles.css` and on the four arrow markers (`#arr-w`, `#arr-t`, `#farr-w`, `#farr-t`) in `site/index.html`, per `.blt/docs/55ee957d04/feedback-8.md` (which replaces the fill in `feedback-7.md` and the outline option in `round-06/decision.md`). Kept marker size `5` by `5` and added no outline.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (`lead-1`) case group: macOS/Linux and Windows commands with `Copy`, `Copied`, `Selected` | Playwright check across `320`, `759`, `760`, `761`, `768`, and `1280` px (JS on and off): zero intersection between `pre`, last command char, and `.copy-btn` on either tab or label. At `761`, `768`, and `1280` px the horizontal gap is `12.0 px` (`preW` shrinks as button grows: e.g. `768x800` unix `629.1`/`614.6`/`600.2 px`). At `320`, `759`, and `760` px the button sits in its own row above `pre` (`vGap=0.0 px`). At narrow widths scrolling `pre` reaches the last character cleanly inside `pre`. Screenshots inspected for `320`, `760`, `761`, `768`, and `1280` px. |
| D1 copy, selection, and JS-off panels | Playwright check at `768` and `1280` px: clicking Copy writes the exact original command string for both tabs and sets `Copied`; rejecting clipboard write selects the exact original string and sets `Selected`. With JS off at all 6 widths, both install panels are visible and `.copy-btn` is `display: none`. |
| D2 (`lead-2`) case group: normal and dashed paths and arrowheads in both wide and tall diagrams | `grep` confirmed no `#8296c6` remains in `site/`. Playwright check at `320`, `760`, and `1280` px: all visible `.d-path path` strokes and all four markers (`#arr-w`, `#arr-t`, `#farr-w`, `#farr-t`) use `#778cbf` on `#fffdf8` (`3.285:1`, >= `3:1`), size `5x5`, no stroke outline on markers. Zero label/node box overlaps. Screenshots inspected for both diagrams at `1280` px and mobile Loop diagram at `320` px. |
| No overflow and hero preserved | Playwright check: `document.documentElement.scrollWidth <= window.innerWidth` at `320`, `759`, `760`, `761`, `768`, and `1280` px (JS on and off), and with `details.other-ways` open at `320` and `1280` px. Zero console or page errors. Hero `.actions` bottom at `1280x800` is `717.7 px`. |

## Contract notes

None listed in the round 07 header.

## Checks run

- `git diff --check`: exit 0.
- `cargo fmt --check`: exit 0.
- `cargo run -q --locked -- check`: exit 0 (`registry is clean`).
- `cargo clippy -q --locked --all-targets -- -D warnings`: exit 0.
- `cargo test -q --locked`: exit 0 (`14 + 0 + 75 + 810 + 23 + 0 + 0` = 922 passed, 0 failed, 1 ignored).
- Playwright probe script (`tmp/verify_b206.js`, deleted after checks along with `tmp/b206-shots/`): exit 0, `ALL PLAYWRIGHT CHECKS PASSED`.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b206
Branch: b206-rewrite-the-billet-site-by-topic-with-the-problem-it-solves-at-the-top
Fingerprint: HEAD b137fc4f975c181367a936b760c7af430820e0d2 diff 8b4e873a9adb untracked e69de29bb2d1
Change: 8af69637975bdb037b4609b204de8e7ae757dea2
Change base: b137fc4f975c181367a936b760c7af430820e0d2
Change tree: 2c23da7eb476eee3c0744156108933cf631c08cf
