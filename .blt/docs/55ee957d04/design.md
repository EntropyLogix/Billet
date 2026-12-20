# Design: B206

## Goal

Rewrite `site/index.html` so a new reader sees the problem, the answer, the key benefits, and the install link on the first screen (`1280x800`, no scroll). Organize the rest of the page by topic with a jump menu, fix install clarity (one recommended command per OS, three first steps, other ways folded), and make every claim, command, flag, and agent list true for `main`.

A local preview with real texts lives next to this document at `.blt/docs/55ee957d04/mockup.html` (no build step, no external files). Nothing in `site/` is changed in this role.

## Decisions

- **First-screen heading:** "Your coding agents need a shared plan *and a second pair of eyes.*" — Uses the navigator note idea: states the problem in the words of a person using coding agents and leads directly into Billet and `blt-loop`.
- **Page structure:** Single page split into seven in-page sections in order: Billet (`#billet`), Loop (`#blt-loop`), Navigator (`#navigator`), Repositories (`#repositories`), How to work (`#how-to-work`), FAQ (`#faq`), and Install (`#install`), with a sticky topic jump bar in the same order — Works with no JavaScript, no build step, keeps deep links and page search, and places Navigator right after Loop because it is the main long-running role.
- **Topic label:** Use `Loop` (not `blt-loop`) in the topic menu so all menu labels are capitalized words. Keep the `#blt-loop` anchor ID so existing links still work.
- **Section intro pattern:** Billet, Loop, Navigator, and Repositories all use the same opening pattern before any command, card, or diagram: `h2` heading, one short lead sentence, then a short paragraph (2–4 sentences) saying what problem it solves and how in plain words.
- **Line-break rules:** At `1280px`, let `h2` headings use the full content width (`max-width: 100%`) with `text-wrap: balance`, and let `.section-lead` use full width so each fits cleanly on one line. Keep running text (`.section-problem`, FAQ answers, notes) wrapped nicely with `text-wrap: pretty` (`.section-problem` at `max-width: 76ch`, `.plain-words-note` aligned to the `820px` steps list). No single word sits alone on the last line of a heading at `1280px`.
- **Loop agent invocation:** Say first that one agent is enough (every role runs as a fresh session of it; using different agents or models for writing and auditing is a choice). Put the agent list inside a native folded `<details>` ("How to call it in your agent") with two columns: `Agent` and `What to type` (remove `Skill directory`).
- **Navigator explanation:** Explain why a long session matters, the context-reset problem, `navigate save`/`load`, and that `blt-loop` (not the model) keeps files, numbers, index, and search in order so tokens go to the project. Show the 3-step cycle strip (`Work and note` → `Save` → `Reset, load, and go on`), then short cards for Cruise mode and the Work contract. Remove the link to `loop/README.md#navigator` (that file is for agents); say instead that you can ask the navigator how it works in your session.
- **Plain-words guidance:** Under the `How to work` heading, show a clear callout explaining that you do not have to type the commands—`blt init` tells your agent how Billet works so you can ask in words—while approving and closing stay yours unless you tell the agent. Repeat this in one short line under `Three first steps` in Install (installing and `blt init` come first).
- **Duplicate issue numbers FAQ:** Add a new FAQ item explaining random keys, manual `blt update KEY --number N` inside one repository (`blt check`, `blt list`, `blt ready`), and automatic renumbering between a fork and upstream (`sync`, `contribute`, `receive`). Shorten the earlier "edit the same issue" FAQ item so it does not repeat that fact.
- **Install `gh` requirement:** Name both `receive` and `contribute` wherever `gh` is mentioned (shell tab, PowerShell tab, and FAQ).
- **Install section:** Progressive-enhancement tabs (`macOS and Linux` shell installer, `Windows (PowerShell)`) — With JS enabled, shows one OS tab at a time with copy button and auto-selects Windows when detected. With JS disabled, shows both labeled commands stacked so all content stays readable.
- **Alternative installs:** Fold Homebrew and Cargo inside native `<details>` ("Other ways, choose one"), each with what it installs and its next step — Keeps the main path clear and works with no JS.
- **Known `main` fixes:**
  - Cargo installs both `blt` and `blt-loop` (not the agent skill). To install the skill from a clone, run `cargo install --path . --locked` first, then `loop/install.sh` (verified in `Cargo.toml` and `loop/install.sh`).
  - Supported agents list adds OpenCode (`@blt-loop`) and Pi (`/skill:blt-loop`) next to Claude Code (`/blt-loop`), Codex (`$blt-loop`), Devin (`/agents:blt-loop`), and Google Antigravity (`/blt-loop`) (verified in `loop/SKILL.md` and `loop/install.sh`).
  - Remove the duplicate `loop-install` block from the `blt-loop` section; link to `#install` instead.
  - Add the optional Gate audit (`blt-loop audit ID --gate`) to the `blt-loop` flow diagram and summary (verified in `loop/README.md`).
- **Keep current visual system:** Retain Billet's warm paper (`#f5f1e8` / `#e9e4d9`), ink (`#172027`), blue (`#2f62e5`), coral (`#e8795d`), monospace/sans pairing, hard-offset shadows, and folder/paper illustration. Darken secondary text tokens (`--muted: #4e5962`, `--blue-text: #2149b8`, `--coral-display: #c94f31`, `--coral-text: #a23d24`) so contrast meets WCAG AA on both paper backgrounds.
- **Mockup preview bar:** `mockup.html` injects a small bottom-right preview bar (`Full`, `1280×800`, `760px`, `320px`) via JS on desktop only so a reviewer can inspect phone and desktop widths in one file. Do not copy this preview bar into `site/`.
- **Card code selector rule:** Use direct-child selectors (`.flow-card > code`, `.first-step-card > code`) so only the command at the top of a card renders as a block; `<code>` inside card paragraphs stays inline.
- **Shortened middle sections:** Keep `Loop`, `Repositories`, and `Navigator` concise on the landing page (dropping the 4-row fork number table from the page) and link to the README anchors (`#gate`, `#work-in-a-fork`, `#issue-numbers-in-a-fork`) for full details. Do not link to `loop/README.md#navigator`.
- **Basic layout math (`1280x800`):** Top bar (64 px) + sticky topic bar (52 px) + hero section (644 px, CTA bottom 718 px) = 760 px total, leaving margin with no vertical scroll. Total page height at `1280px`: `7489 px` (pass 2 was `7268 px`; pass 1 was `8809 px`).

## Views and states

### Top bar and topic jump menu
- **Top bar:** `Billet` wordmark on the left; `README`, `Specification` (hidden below `760px`), and `GitHub` button on the right.
- **Topic jump menu:** Sticky bar directly under the top bar with links to `Billet`, `Loop`, `Navigator`, `Repositories`, `How to work`, `FAQ`, and `Install` (accented on the right on desktop).
- **States:** Default (inactive links in `--muted`); hover (`--paper-alt` background); current section (`aria-current="location"` with `--card` fill and `--ink` border, updated by `IntersectionObserver` when JS is on). On `320px` and `760px`, the bar scrolls horizontally inside itself with no page overflow.

### First screen (Hero)
Order, top to bottom, visible with no scroll on `1280x800`:
1. Main heading (`h1`): the problem.
2. Answer paragraph: Billet + `blt-loop`.
3. Five short feature lines (what the reader gets, no command names).
4. Primary button `Install Billet` (`#install`) + secondary link `See how to work` (`#how-to-work`).
Right column (desktop `> 960px` only): compact folder/paper art (`aria-hidden="true"`).

### Topic sections
1. **Billet (`#billet`, alt background):** Heading, one-line lead, short problem paragraph (no outside tracker drift, works offline and across branches), 4-card workflow (`blt add`, `blt claim`, `blt review`, `blt close`), 5-status strip (`proposed` → `open` → `claimed` → `review` → `closed`) with human-decision note, 3-card row (Project memory, Agent setup, Worktrees & checks), links to `README.md` and `SPEC.md`.
2. **Loop (`#blt-loop`):** Heading, one-line lead, short problem paragraph (writing and auditing in one chat misses mistakes), `/blt-loop work ID` callout, responsive inline SVG review loop diagram (wide `1120×400` and tall `340×872`; includes optional Gate audit and Contribute), compact 3-card role summary (Plan & contract, Build & audit, Close & archive), plain note that one agent is enough, folded `<details>` (`How to call it in your agent`) with 2-column table (`Agent`, `What to type`), one-line note on `loop.json`, `worktree`, `status`, `report`, `stats`, and `accept`, links to `loop/README.md`, `loop/README.md#gate`, and `#install`.
3. **Navigator (`#navigator`, alt background):** Heading, one-line lead, short problem paragraph (context resets lose decisions; `blt-loop` keeps files, numbers, index, and search in order so tokens go to the project; `navigate save`/`load`), `/blt-loop navigate` callout, 3-step cycle strip (`Work and note` → `Save` → `Reset, load, and go on`), 2-card summary (Cruise mode, Work contract), plain line saying you can ask the navigator how it works in your session (no link to `loop/README.md#navigator`).
4. **Repositories (`#repositories`):** Heading, one-line lead, short problem paragraph (outside work has unknown issues, numbers, and code; `receive` audits only the diff before `main`; `sync` brings numbers in order), compact responsive inline SVG fork/upstream diagram (wide `1120×264` + tall `340×540`), short 3-card command summary (`contribute`, `receive`, `sync`), one-line note on open/closed upstream issues and the `blt add` number hold, links to `loop/README.md#work-in-a-fork` and `loop/README.md#issue-numbers-in-a-fork`.
5. **How to work (`#how-to-work`, alt background):** Heading, clear plain-words callout ("You do not have to type these commands..."), one-line lead, five numbered steps from `blt init` to `blt-loop archive`/`report`/`stats`, with three ways to run step 3 (hands-off `work`, one role at a time, or `navigate cruise`).
6. **FAQ (`#faq`):** Eleven native `<details>`/`<summary>` items (closed by default, expandable with no JS), including a shortened "edit the same issue" answer and a new "same issue number" answer.
7. **Install (`#install`, alt background):**
   - **OS tabs (JS on):** One active panel at a time (`macOS and Linux` or `Windows (PowerShell)`). Active tab has dark fill matching the code block. Copy button shows `Copy` → `Copied` (or `Selected` if Clipboard API is unavailable) for 1.6 s. Both OS notes say `gh` is needed for `receive` or `contribute`.
   - **No-JS state:** Both OS panels stack visibly with subheadings; copy buttons and tab bar stay hidden.
   - **Always visible below:** `Three first steps` heading, one short line noting you can ask your agent in words after installing and `blt init`, and the three step cards (`blt init`, `blt add "Your first task"`, `/blt-loop work B1`).
   - **Folded alternatives:** Native `<details>` labeled `Other ways, choose one` (closed by default, `Show` / `Hide` label). Contains Homebrew and Cargo, each with command, what it installs, and next step.

### Empty / loading / error states
This is a static documentation page with no remote fetch or login. There are no empty or loading states. The only runtime action is clipboard copy, which falls back to selecting the command text (`Selected`) if `navigator.clipboard.writeText` is unavailable.

### Text layout mock-up (desktop `1280x800` first screen)
```text
+----------------------------------------------------------------------+
| Billet                                 README  Specification [GitHub]|
+----------------------------------------------------------------------+
| Billet  Loop  Navigator  Repositories  How to work  FAQ     [Install] |
+----------------------------------------------------------------------+
|                                                                      |
| Your coding agents need a shared              [  B12  ]              |
| plan and a second pair of eyes.               [folder ]  [B13]       |
|                                         [B14]                        |
| Billet keeps a project's work in its                                 |
| Git repository, so people and AI                                     |
| coding agents plan, claim, and close                                 |
| issues in one place, with no outside                                 |
| tracker. blt-loop has one agent's                                    |
| work audited by another before it                                    |
| reaches main.                                                        |
|                                                                      |
| [] Issues live as Markdown files     [] Clear ownership and blockers |
| [] Independent review before main    [] Decisions and history in Git |
| [] Works with Claude Code, Codex, Devin, Antigravity, OpenCode, Pi   |
|                                                                      |
| [ Install Billet ]   See how to work                                 |
+----------------------------------------------------------------------+
```

### Text layout mock-up (phone `320px`)
```text
+-----------------------------+
| Billet             [GitHub] |
+-----------------------------+
| Billet Loop Navigator >       |
+-----------------------------+
| Your coding agents need a   |
| shared plan and a second    |
| pair of eyes.               |
|                             |
| Billet keeps a project's    |
| work in its Git repository... |
|                             |
| [] Issues live as Markdown  |
| [] Clear ownership...       |
| [] Independent review...    |
| [] Decisions in Git         |
| [] Works with 6 agents      |
|                             |
| [ Install Billet ]          |
| See how to work             |
+-----------------------------+
```

## Texts

### First screen
- **Heading (`h1`):** `Your coding agents need a shared plan and a second pair of eyes.`
- **Answer:** `Billet keeps a project's work in its Git repository, so people and AI coding agents plan, claim, and close issues in one place, with no outside tracker. blt-loop has one agent's work audited by another before it reaches main.`
- **Feature lines:**
  1. `Issues live as Markdown files beside your code.`
  2. `Clear ownership and blockers stop duplicate work.`
  3. `Independent review before code merges into main.`
  4. `Decisions, notes, and history stay in Git.`
  5. `Works with Claude Code, Codex, Devin, Antigravity, OpenCode, and Pi.`
- **Actions:** `Install Billet`, `See how to work`.

### Topic labels
`Billet` · `Loop` · `Navigator` · `Repositories` · `How to work` · `FAQ` · `Install`

### Install section
- **Heading:** `Install Billet in one command.`
- **macOS and Linux tab:**
  - Command: `curl -fsSL https://raw.githubusercontent.com/EntropyLogix/Billet/main/install.sh | sh`
  - What it installs: `Installs blt, blt-loop, and the agent skill for Claude Code, Codex, Devin, Antigravity, OpenCode, and Pi.`
  - Note: `Also works in WSL. Needs git (and gh for receive or contribute). Add --no-loop after sh -s -- for blt only, or --alias NAME for a short skill name.`
- **Windows (PowerShell) tab:**
  - Command: `irm https://raw.githubusercontent.com/EntropyLogix/Billet/main/install.ps1 | iex`
  - What it installs: `Installs blt.exe, blt-loop.exe, and the agent skill for Claude Code, Codex, Devin, Antigravity, OpenCode, and Pi.`
  - Note: `No Git Bash needed. Needs git (and gh for receive or contribute). Installs to %LOCALAPPDATA%\Programs\blt and updates PATH. To pass -NoLoop or -Alias NAME, download install.ps1 and run it directly.`
- **Three first steps:**
  - Plain-words note: `Install and run blt init first; then you can ask your agent in words instead of typing steps 2 and 3.`
  1. `blt init` — `Create .blt/, add one line to AGENTS.md, and add project hooks.`
  2. `blt add "Your first task"` — `Add an open issue (B1) to your repository.`
  3. `/blt-loop work B1` — `Run the review loop (Codex: $blt-loop, OpenCode: @blt-loop, Pi: /skill:blt-loop, Devin: /agents:blt-loop).`
- **Folded alternatives (`Other ways, choose one`):**
  - **Homebrew (macOS and Linux):** `brew install entropylogix/tap/blt`
    - Installs: `blt` and puts the `blt-loop` files in place (does not link the agent skill yet).
    - Next step: Run `sh "$(brew --prefix)/share/blt/loop/install.sh"` (the `Next:` command that `brew` prints). Run it again after `brew upgrade blt`.
  - **Cargo (any platform, Rust 1.89 or newer):** `cargo install --locked blt`
    - Installs: both `blt` and `blt-loop` binaries (not the agent skill).
    - Next step: Run `blt` and `blt-loop` from your terminal right away. To install the agent skill from a clone, run `cargo install --path . --locked` in that checkout, then run `loop/install.sh`.

Full section texts (Billet, `blt-loop`, Repositories, Navigator, How to work, FAQ) are written verbatim in `.blt/docs/55ee957d04/mockup.html`.

## Interactions

- **Topic jump links:** Native anchor scroll (`scroll-behavior: smooth; scroll-padding-top: 64px`) to clear the sticky topic bar. `IntersectionObserver` sets `aria-current="location"` on the active link (JS optional).
- **OS install tabs:** Click or keyboard (`ArrowLeft`, `ArrowRight`, `ArrowUp`, `ArrowDown`, `Home`, `End`) switches `aria-selected`, `tabindex`, and `hidden`. Auto-selects Windows on load if the user agent platform contains `Win`.
- **Copy buttons:** Copy the exact command string with `navigator.clipboard.writeText`, update label to `Copied` for 1.6 s. Fallback selects the text and shows `Selected`.
- **FAQ and Other ways:** Native HTML `<details>`/`<summary>` toggle on click, `Enter`, or `Space` (no JS needed).
- **No JavaScript:** Every section, both OS install commands, the three first steps, Homebrew, Cargo, and all FAQ answers are readable and interactive using plain HTML.

## Accessibility

- Skip link (`Skip to content` → `#main`) at top of body.
- Landmarks: `<header>`, `<nav aria-label="Project links">`, `<nav aria-label="Page topics">`, `<main id="main">`, `<footer>`. Every section uses `aria-labelledby` pointing to its heading.
- Decorative hero art uses `aria-hidden="true"`. Both wide and tall inline SVGs use `role="img"`, `<title>`, and `<desc>`.
- Install tabs follow the WAI-ARIA tabs pattern (`role="tablist"`, `role="tab"`, `role="tabpanel"`, `aria-selected`, `aria-controls`, `aria-labelledby`, roving `tabindex`).
- Visible `3px` focus outline (`:focus-visible`) on links, buttons, and `<summary>`.
- Tables wrap in `.table-wrap` (`overflow-x: auto`) and code blocks scroll inside `<pre>` so `320px` viewports have zero horizontal page scroll.
- Verified color contrast ratios (WCAG AA):
  - `#172027` on `#f5f1e8`: `14.64:1` (`13.02:1` on `#e9e4d9`, `16.24:1` on `#fffdf8`)
  - `#4e5962` on `#f5f1e8`: `6.36:1` (`5.65:1` on `#e9e4d9`, `7.05:1` on `#fffdf8`)
  - `#2149b8` on `#f5f1e8`: `6.87:1` (`6.11:1` on `#e9e4d9`, `7.62:1` on `#fffdf8`)
  - `#ffffff` on `#2f62e5` button: `5.25:1`
  - `#c94f31` display accent on `#f5f1e8`: `4.01:1` (large text AA)
  - `#a23d24` small label on `#fffdf8`: `6.40:1`
  - `#e8edf7` on `#172027`: `14.06:1`
  - `#ffffff` on `#25333e`: `12.95:1`

## Pass 3 browser checks

Checked `.blt/docs/55ee957d04/mockup.html` in headless Chromium (Playwright) with screenshots saved outside the repository:
- `1280×800`: total height `7489 px`, no horizontal overflow (`scrollWidth = 1280`), hero CTA bottom unchanged at `718 px`. Section heights: `hero` `644 px`, `billet` `919 px`, `blt-loop` `1310 px`, `navigator` `855 px`, `repositories` `889 px`, `how-to-work` `1100 px`, `faq` `830 px`, `install` `799 px`.
- Line breaks at `1280×800`: every `h2` fits on one line with zero single-word orphans; every `.section-lead` fits on one line (`72ch`–`80ch`); `.section-problem` wraps cleanly (`3–5` lines, no stubs); `.plain-words-note` matches the `820 px` width of `.steps-list` (`3` lines); `.first-steps-note` fits on one line.
- Structure checks: nav order is `Billet`, `Loop`, `Navigator`, `Repositories`, `How to work`, `FAQ`, `Install`; Loop folded agent table has 2 columns (`Agent`, `What to type`); Navigator has no link to `loop/README.md#navigator`.
- `760×900` (`9591 px`) and `320×680` (`13603 px`): no horizontal overflow (`scrollWidth === innerWidth`).
- JavaScript disabled (`1280×800`, `7740 px`): no horizontal overflow, both OS install panels visible, folded agent table and FAQ accessible.
- Inline `<code>` inside `.flow-card p`, `.first-step-card p`, `.info-card p`, and `.cycle-step p` renders inline; only card command headings render as blocks.

## Open questions

None blocking development. Adam accepted the mockup and its first screen on 2026-12-20 with the pass 3 changes in `.blt/docs/55ee957d04/feedback-3.md`. Adam should review the updated pass 3 mockup before closing out design, and later confirm the live `site/index.html`.
