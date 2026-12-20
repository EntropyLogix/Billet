# Audit: B206, round 07 (lead)

## Verdict

accepted

## Code state

- `blt-loop audit B206` and `blt-loop status B206` match the handoff: HEAD `b137fc4f975c181367a936b760c7af430820e0d2`, diff `8b4e873a9adb`, untracked `e69de29bb2d1`. Only `site/index.html` and `site/styles.css` differ from the base.

## Findings

None.

## Verified claims

- Round 06 D1: `site/styles.css:893-925,1077-1080` gives the command and button separate space. Chromium checked 36 cases: both OS tabs, `Copy`, `Copied`, and `Selected`, at 320, 759, 760, 761, 768, and 1280 px. The button is in a separate row through 760 px, with a 12 px gap from the command above 760 px. A long command scrolls to its last letter. At 768 px the text box can extend by less than a pixel, but the last letter still paints in full at pixel ratios 1, 2, and 4. A clipboard stub got the exact command, and a refused clipboard write selected the same string.
- Round 06 D2: Computed styles at 320, 760, and 1280 px show `#778cbf` on the normal and dashed paths and all four arrowheads over `#fffdf8`: `3.285:1`. All markers are `5` by `5`, with no outline, as set in `feedback-8.md`. The SVG text boxes stay inside their nodes or clear of node edges. No `#8296c6` remains in `site/`.
- Chromium found no horizontal page scroll at all six widths with or without JS, including with the folded parts open. Without JS both OS panels are labeled and visible, Copy and the tab bar are hidden, and Enter opens the FAQ, agent list, and other install methods. With JS the OS tabs work by click and arrow/Home/End keys, with the right tab, panel, and visible focus.
- The local calm trial and the site have the same HTML except the four arrow fills, and the same header, hero, and section positions before Install at 320, 760, and 1280 px. At 1280x800 the hero actions end at `717.7 px` and all topic headings fit on one line. Code in card sentences stays inline. The sampled small text, links, inline code, tabs, and Copy meet `4.5:1`; the large hero accent meets `3:1`.
- Round 03 D1 and D3: all eight jumps and the old `#flow` link work with or without JS. The active topic follows the jumps and clears on return to the hero. At 1280x800, moving the Loop start from 290 px to 278 px and back gives Billet, Loop, Billet. For D2, `blt-loop config --show` in a scratch registry showed `worktree` when set in `.blt/config.json` and reported `mode` as unknown in `loop.json`.
- I checked the page diff against the contract, design, and later feedback. I checked the commands and agent calls against `main:README.md`, `main:loop/README.md`, and `main:loop/SKILL.md`; the install paths and flags against the installers, Cargo manifest, and Homebrew formula on `main`. `blt show B206` and `feedback-5.md` record Adam's review of the mockup and site. Round 07 changes no page text.
- `git diff --check`, `cargo fmt --all -- --check`, `cargo run -q --locked -- check`, and `cargo clippy -q --locked --all-targets -- -D warnings` passed. `cargo test -q --locked` and `cargo +1.89 test -q --locked` each passed 922 tests with one ignored. Worktree status after the probes still lists just the two site files.
- No `Contract notes:` IDs were listed. No mutants: this is a later round with no changed tests; browser probes cover both fixes.

## Not verified

- Browser checks used local Chromium. No other browser, screen reader, hosted page, or live installer was run.
