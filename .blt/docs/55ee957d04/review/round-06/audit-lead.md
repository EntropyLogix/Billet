# Audit: B206, round 06 (lead)

## Verdict

changes needed

## Code state

- `blt-loop audit B206` and `blt-loop status B206` report a match with the round 06 handoff: HEAD `b137fc4f975c181367a936b760c7af430820e0d2`, diff `70ad923b07f8`, untracked `e69de29bb2d1`. Only `site/index.html` and `site/styles.css` differ from the base.

## Findings

### lead-1 (P1) Copy covers the end of the install command

- Kind: normal use
- Where: `site/styles.css:893-920,1072-1074`; commands at `site/index.html:638-652`.
- Problem: Just above the mobile breakpoint, the command and the button share a row. The right padding adds scroll space but does not stop the button from painting over command text. Cases in this group: macOS and Linux with `Copy`, `Copied`, or `Selected`; Windows with `Selected`.
- Reproduce: Open `site/index.html#install` in Chromium with JS on at 768x800. On the macOS and Linux tab, `Copy` covers `sh` at the end of the command. A screenshot and a text-range check both show it. With clipboard writes allowed, `Copied` covers `| sh`. Reject a clipboard write: `Selected` covers `h | sh` on that tab and the last `x` of `iex` on Windows. The copied or selected text itself is still correct.
- Expected: No button state covers either command at any width. If a command is too long, it scrolls in its own space.

### lead-2 (P2) Flow arrows do not meet non-text contrast

- Kind: normal use
- Where: `site/styles.css:708-728`; `site/index.html:146-147,218-219,444-445,478-479`.
- Problem: The line and arrowhead color is `#8296c6` on `#fffdf8`, a ratio of `2.898:1`. The arrows are needed to read the flow, for example to see where Gate and Lead send work back in Loop. The labels and nearby text do not show every direction without the arrows. Cases in this group: normal and dashed arrows, in both wide and tall Loop and Repositories diagrams. This is a non-text contrast issue (WCAG 2.2, 1.4.11), not a text contrast issue.
- Reproduce: At 1280 px and 320 px, inspect a visible `.d-path path` stroke, the marker fill it uses, and the background of `.diagram-figure` in both diagrams. Calculate the WCAG contrast from those colors; it is below `3:1` without rounding.
- Expected: The visible paths and arrowheads reach `3:1` against the card. Keep the calm style and the approved marker fill and size; a dark enough outline can keep the fill and make the direction clear.

## Verified claims

- `feedback-7.md` and `calm.css`: the colors and lighter borders are in the existing rules, with no extra block at the end or `!important`. The three command callouts have no shadow, as asked in round 06, which replaces round 05. All four markers have fill `#8296c6` and size `5` by `5`. The CSS variable scan found no unused variables; the old code colors and `.lead code` override are gone.
- `cmp` and Chromium: `site/index.html` is byte for byte the same as the local trial. Full-page PNGs match with details closed and open at 1280x800, 760x900, and 320x680. Screenshots of Install, the comparison, the diagrams, and the callouts match as well. No console, page, or request errors. Page scroll widths equal the viewport widths; page heights are 8886, 11780, and 17133 px.
- At 1280x800 the header, topic bar, heading, answer, five features, and Install CTA fit. The CTA ends at `719.7 px`; all eight `h2` headings use one line. At 320, 760, and 1280 px the transformed SVG label boxes do not cross a node edge, and the code inside sentences in both card types is inline. Only each card's top command is block.
- Chromium: all eight topic jumps work at all three widths. Round 03 D1 still holds: Billet then back to the hero clears the current link, and moving the Loop start just outside, inside, and outside the active band gives Billet, Loop, Billet. D3 also holds: direct `#flow` and `#billet` links land at the right place with JS on or off.
- With JS off, both install panels and the three first steps are visible; Enter or Space opens the agent list, FAQ, and other install methods. With JS on, mouse and arrow/Home/End choose the right tab, with the right focus and `tabindex`. Clipboard probes got the exact command on both tabs and selected it when the write failed. A real Tab from the selected tab reached Copy with a `3px` focus outline. The selected tab, text link, and FAQ summary also show that outline.
- Computed text colors in Chromium pass their AA size limits. The lowest small-text ratio in the visible text scan was `5.65:1`; the large coral heading accent was `4.01:1`. The Copy button has `5.73:1` at rest and `7.33:1` on hover. The selected and unselected tabs, links, and inline code meet `4.5:1`. The arrow contrast is separate (lead-2).
- The page diff has the agreed topic order, intro pattern, two-column agent table, Gate flow and summary, Navigator reset and chapters, Cruise and three-way comparison, the How to work note and link, the duplicate-number FAQ, and both install paths. `feedback-5.md` still holds: the reset step says `not the whole old talk`, the tip links to Cruise, and all three uses of `peak hours` are plain text. The registry records Adam's first-screen and round 02 site review.
- I compared site commands, flags, links, agent calls, install and `gh` notes, fork rules, and duplicate-number facts with `main:README.md`, `main:loop/README.md`, `main:loop/SKILL.md`, `main:Cargo.toml`, `main:install.sh`, `main:install.ps1`, `main:loop/install.sh`, and `main:packaging/homebrew/formula.sh`. Round 03 D2 still holds: `site/index.html:299` names both files. In a fresh temp directory, `blt-loop config --show` refused `mode` in `loop.json`, showed `worktree` when set in `.blt/config.json`, and showed the checkout default when unset.
- `cargo fmt --check`, `cargo clippy -q --locked --all-targets -- -D warnings`, and the lint with `--target x86_64-pc-windows-msvc` passed. `cargo test -q --locked` and `cargo +1.89 test -q --locked` each passed 922 tests, with one ignored. `cargo run -q --locked -- check` printed `registry is clean`. `git diff --check` passed. The worktree status after the probes still lists just the two site files.
- No `Contract notes:` IDs were listed. No mutants: this is a later round with CSS and SVG style changes, no new or changed test, and the behavior was checked by probes.

## Not verified

- Browser probes used local Chromium. No other browser, live assistive tool, hosted page, or live installer was run.
