# Handoff: B232, round 01

## Summary

Added a short brainstorm part (`#brainstorm`) to section `#navigator` in `site/index.html`, after the reset steps and the two cards and before the tip. Reused existing styles only. No CSS, JS, or other page text changed.

## Changes

- `site/index.html` (`+38/-0`, inside `#navigator` between `.card-grid-2` and `.reset-facts`):
  - Heading `Brainstorm an idea first` (`div.compare-wrap#brainstorm`, `h3.subhead`).
  - Problem in one sentence (`p.section-problem`).
  - How it starts (`div.command-callout`): `/blt-loop navigate brainstorm TOPIC`, asking in words in a navigator session, `CHAPTER.TOPIC` when notes have chapters, and `blt-loop navigate brainstorm` (`--history` adds closed ones).
  - Three steps (`div.cycle-strip` / `ol.cycle-steps`): `01 Talk`, `02 Choose`, `03 Keep` (with link to `#cruise`).
  - One small hypothetical example (`div.cycle-strip`): a simple terminal number-guessing game from idea to `blt add` issues and cruise. Does not claim the game exists or that there is a recording.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Placement in `#navigator` after reset steps and two cards, before tip | `site/index.html:354-391` (directly after `.card-grid-2` and before `.reset-facts`). `git diff --stat`: `site/index.html \| 38 ++++++++++++++++++++++++++++++++++++++`. |
| Problem sentence | `site/index.html:356`: "An idea is talked through in a chat, and the result is lost with the chat or becomes work that nobody questioned." |
| How it starts matches `loop/README.md`, `loop/SKILL.md`, `loop/roles/navigator.md`, `loop/roles/brainstorm.md` | Checked `loop/SKILL.md:49` (`/blt-loop navigate brainstorm TOPIC`), `loop/roles/navigator.md:48-49` (asking in words runs `navigate brainstorm TOPIC` or `CHAPTER.TOPIC`), `loop/README.md:975-985` (`brainstorm`, `--history`, `CHAPTER.TOPIC`). Run in `tmp/brainstorm-verify` using `target/debug/blt-loop`: `blt-loop navigate brainstorm` listed open talks and closed count; `--history` listed closed ones; `blt-loop navigate brainstorm guessing-game` printed role text and open brainstorm. |
| Three steps (`Talk`, `Choose`, `Keep`) match `loop/roles/brainstorm.md` and `loop/README.md` | `loop/roles/brainstorm.md:12,15,23,49-59,71,101-102` and `loop/README.md:902,975-985`. Verified in `tmp/brainstorm-verify`: `--save` wrote `brainstorm/2026-12-20-general.guessing-game.md` (and `brainstorm/2026-12-20-games.guessing-game.md` with chapter `games`); re-running `blt-loop navigate brainstorm guessing-game` printed the saved open brainstorm and open points; `close brainstorm` closed it and `--history` showed it. |
| Small terminal game example; does not say game exists or has a recording | `site/index.html:386-390`: framed as "Suppose you have a loose idea: add a tiny number-guessing game to the terminal." Uses `Question`, `Options`, `Choice`, `Open points`, `Next` (verified required by `src/loop/navigate/brainstorm.rs:12-18` and `--save` run) and `blt add` after another yes. |
| Reuse existing styles; no other text, order, or look changes | `git status --short`: only `M site/index.html`. Reuses `.compare-wrap`, `.subhead`, `.section-problem`, `.command-callout`, `.cycle-strip`, `.cycle-label`, `.cycle-steps`, `.cycle-step`, `.status-note`, `.text-link`. |
| Shows well at 320, 760, and 1280 px, JS on and off, no horizontal overflow, contrast >= 4.5:1, topic bar works | Headless Chromium (`playwright-core`) against local HTTP server serving `site/` at 320, 760, and 1280 px with `javaScriptEnabled: true` and `false`: `errors: []`, `docOverflow: 0`, `bodyOverflow: 0`, `overflows: []`, `contrastIssues: []`, `minContrast: 5.65` (`.section-problem` `rgb(78, 89, 98)` on `rgb(233,228,217)`), `bsVisible: true`, `navExists: 8`. With JS on at all three widths: scrolling to `#navigator` set `aria-current="location"` on `#navigator`; clicking the `#cruise` link in step 03 navigated to `#cruise` and set `aria-current="location"` on `#cruise`. Inspected screenshots at 320, 760, and 1280 px. |
| Note: `blt-loop` on PATH is 1.5.4 | Tested against `target/debug/blt-loop` built from this branch (`main` + worktree), because release 1.5.4 does not have `navigate brainstorm`. |
| Temporary files cleaned up | Deleted `tmp/brainstorm-verify` and `tmp/site-check`. `git status --short` shows only `M site/index.html`. |

## Contract notes

None.

## Checks run

- `cargo build --locked --bin blt --bin blt-loop`: exit 0 (`Finished dev profile in 10.71s`).
- `tmp/brainstorm-verify` run with `target/debug/blt` and `target/debug/blt-loop`: exit 0 (tested `navigate make`, `brainstorm guessing-game`, `brainstorm`, `brainstorm guessing-game --save`, resuming open brainstorm, `close brainstorm`, `brainstorm --history`, chapter `games` with `games.guessing-game --save`).
- Playwright headless Chromium check at 320, 760, 1280 px with JS on and off: exit 0 (0 errors, 0 overflow, 0 contrast issues, min contrast 5.65:1, topic bar active link and `#cruise` anchor jump passed).
- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked --quiet`: exit 0 (14, 0, 75, 816 passed / 1 ignored, 23 passed).
- `cargo +1.89 test --locked --quiet`: exit 0 (14, 0, 75, 816 passed / 1 ignored, 23 passed).

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b232
Branch: b232-add-a-brainstorm-part-to-the-navigator-section-of-the-site
Fingerprint: HEAD 9afe97b83a3cd82ec421df3807626a0c4f230a37 diff bdf4a537e4f2 untracked e69de29bb2d1
