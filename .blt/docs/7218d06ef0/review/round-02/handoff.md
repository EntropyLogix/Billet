# Handoff: B107, round 02

## Summary

Fixed D1-D4. The site shows the fork and upstream flow in both views.
The README explains the number rules and gives the right PR example.

## Changes

- Cap both tall figures at 350 px. Keep the full content width at 320 px.
- Put the eyebrow inside the fork figure, share the SVG classes, and move
  the two tall owner nodes to the right.
- Clarify the open, closed, and post-merge cases in `loop/README.md`.
- Keep the icons local and put the SVG last so browsers that support it
  prefer it to the ICO and PNG fallbacks.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1: Tall text, page width, arrows, and install text | Local Playwright Chromium probe at 320, 760, and 1280 px: no sideways scroll, text overlap, or text or arrow beyond its viewBox. `--no-loop` has one text rect at each width. At 760 px the largest text in each tall SVG is 15.75 px (`fontSize` times screen scale), below the 16 px body text. At 320 px it is 12.6 px as before. |
| D2: Fork table | `loop/README.md` has four columns and five cases. `fork_contribute` and `fork_branch` in `loop/bin/loop` check for upstream close, require local close, and keep an open upstream issue's number. `fork_replay`, `fork_filtered`, and `fork_pick` keep files for a closed upstream issue and skip a pick only when nothing is staged. `receive_prepare_candidate` uses the base number for a known issue. `receive_check_pr` checks PR state and stops if the PR is not open. The last row is only for a rerun after merge. |
| D3: PR example | The README has the exact sentence. `git show 0100892:.blt/closed/01c7bf.md` and `git show 969d4d8:.blt/closed/01c7bf.md` show the PR #2 changes from B118 to B122 to B130. The same check for `.blt/closed/42192b.md` at `5429a4a` and `fd94ace` shows B102 for PR #3. |
| D4: Figure placement and style | Chromium found the fork figure next to the loop figure, its eyebrow first, and `loop-node`, `loop-path`, and `loop-label` in both fork SVGs. The tall owner nodes have center x=245; contributor nodes have center x=200. |
| Fork steps and access | Chromium found six arrows, all seven steps in order, and the Contributor, Owner, Contributor labels in both views. At each width one fork image was shown with the exact title and full description in the accessibility tree. |
| Summary and README link | Chromium found the exact site sentence and checked it against the README. `site/index.html` links to the new README heading on the GitHub host the site already uses. |
| Favicon | `file site/favicon.*` identifies an SVG, an ICO, and a PNG; the SVG has the four design colors. Chromium got HTTP 200 for all three local icons. No request left the local server. The icon a browser shows in its tab was not checked. |

## Contract notes

None.

## Checks run

- `cargo fmt --check`
- `cargo clippy --locked --all-targets --quiet -- -D warnings`
- `cargo test --locked --quiet`: 13 unit and 323 integration tests passed.
- `cargo run --locked --quiet -- check`: `registry is clean`.
- `git diff --check`
- Local Playwright Chromium probe: passed at 320, 760, and 1280 px. The
  Pages workflow has no site test gate.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b107
Branch: b107-show-the-pull-request-flow-on-the-site
Fingerprint: HEAD 64968eb482fe673c811e1dbe49c1fd7ef1c38482 diff 997a0da78c18 untracked b6ae1e697531
Change: ba753ea4e64b1f5ea8c1f241177aab5e4b8f5c00
