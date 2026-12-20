# Audit: B206, round 03 (lead)

## Verdict

changes needed

## Code state

- `blt-loop audit B206` and `blt-loop status B206` both say that the code matches the round 03 handoff: HEAD `b137fc4f975c181367a936b760c7af430820e0d2`, diff `94e77366d79a`, untracked `e69de29bb2d1`. Only `site/index.html` and `site/styles.css` differ from the base.

## Findings

### lead-1 (P1) The topic bar keeps a stale current link

- Kind: normal use
- Where: `site/index.html:795-804`.
- Problem: The observer sets a link on entry but does not clear or replace it on exit. Cases in this group: a topic stays current on the hero after a return to the top; a later topic stays current after scrolling back across its start.
- Reproduce: In Chromium at 1280x800, scroll well into Billet, then return to the top. Billet keeps `aria-current="location"`. Next, scroll so the top of Loop is 290 px from the top of the viewport, then 278 px, then 290 px again. The current link is Billet, Loop, Loop. The same cases also fail at 320 and 760 px, using the lower edge of the active band for that viewport.
- Expected: No topic is current on the hero. On the return from Loop to Billet, Billet is current again.

### lead-2 (P2) The Loop section names the wrong file for worktree mode

- Kind: normal use
- Where: `site/index.html:299`; compare `main:loop/README.md:499-529` and `site/index.html:540`.
- Problem: The note says to set both roles and `worktree` mode in `loop.json`. That file is for role profiles; the project mode has a different file. Setting `mode` in the file named by the note leaves the project in checkout mode and makes its profile file invalid.
- Reproduce: In a new temp Git repo, use `.blt/config.json` with only `{"prefix":"B"}` and `$XDG_CONFIG_HOME/blt/loop.json` with `{"mode":"worktree"}`. Run `blt-loop config --show`: it prints `unknown key "mode"`, that `work` refuses the file, and that the mode is not set. Use `{}` in the role file and `{"prefix":"B","loop":{"mode":"worktree"}}` in `.blt/config.json`: it prints `Loop mode: worktree (.blt/config.json)`.
- Expected: The Loop note names `loop.json` for roles and `.blt/config.json` for the project mode.

### lead-3 (P2) An old link to the Billet flow no longer jumps

- Kind: normal use
- Where: `site/index.html:74-87`; `design.md`, Decisions (keep deep links).
- Problem: The base page has `#flow` at its Billet issue flow. The rewrite moves that flow into `#billet` but drops the old anchor.
- Reproduce: Check `git show b137fc4f:site/index.html` for `id="flow"`. Open the new page with `#flow` in Chromium; it has no `:target`. The old `#blt-loop` and `#install` links still resolve.
- Expected: An old `#flow` link lands at the Billet issue flow, with the new menu and `#billet` link unchanged.

## Verified claims

- The accepted round 02 page is the base for the three round 03 edits. I reversed just those edits in a temp copy and hashed the Git diff with `git hash-object --stdin`. It matches the round 02 handoff (`32d4d6596a01`), with the same CSS. No other change slipped in.
- `feedback-5.md`: reset step 3 says `not the whole old talk`; the next card still says that load brings the last exchanges (`site/index.html:339,347`). The reset tip has the only Navigator link to `#cruise`; the old last line is gone (`:355-360`). Cruise has `peak hours` three times as text (`:408,415,419`). `rg` found no old strings (exit 1 means no match).
- Chromium at 320x680, 760x900, and 1280x800: page scroll widths were 320, 760, and 1280; page heights matched the handoff (16990, 11747, 8831). Only the topic bar scrolls sideways at 320 (667 px in a 320 px bar). The new tip link jumps to Cruise at all three sizes. There were no page or console errors. On the 1280x800 first screen the CTA ends at 718 px, all five features fit, and all eight `h2` headings have one line. I checked screenshots of the first screen and the reset tip.
- Chromium probes covered all eight keyboard topic jumps, the skip link, the mouse and all tab keys, both exact copy strings and the rejected clipboard write fallback. Scroll highlighting works well inside each topic; its exit cases fail (lead-1). With JS off, both named install panels, all sections, and the first three steps are visible; Enter and Space work on the agent table, FAQ, and other install methods. Box checks on the wide and tall SVGs found no label overlap. Code at the top of a flow or first step card is block; code in its sentences is inline.
- The diff has the topic order, lead and problem text, one-agent note and two-column table, Gate audit, Navigator chapters and reset choices, Cruise flow and three-way comparison, the short How to work link, and the duplicate-number FAQ. I checked these against the issue, `design.md`, and `feedback-3.md` through `feedback-5.md`. The later feedback moves the Navigator-to-Cruise link into the reset tip.
- I compared the site commands and notes with `main`: `README.md` (issue commands, duplicate numbers, hooks, MCP and install), `loop/README.md` and `loop/SKILL.md` (loop roles, agent calls, work, cruise, reset, gate and forks), `Cargo.toml`, `install.sh`, `install.ps1`, `loop/install.sh`, and the Homebrew formula script (binaries, skill, flags and paths). The mode file does not match (lead-2). The contrast pairs in `design.md` meet AA by calculation from `site/styles.css`.
- Gates passed: `cargo fmt --check`, `cargo clippy -q --locked --all-targets -- -D warnings`, the same lint for the installed `x86_64-pc-windows-msvc` target, `cargo test -q --locked` (922 passed, one ignored), and `cargo run -q --locked -- check` (`registry is clean`). No `Contract notes:` IDs were listed. Adam's live round 02 review is in `blt show B206`; the round 03 edits leave the accepted first screen as it was.
- No mutants: round 03 changes text and one link, adds no test, and the link and page behavior were checked by probes.

## Not verified

- No live install or hosted link was run. Installer, CLI, and README links were checked against local files on `main`. Browser checks used local Chromium; they do not cover other browsers or live assistive tools.
