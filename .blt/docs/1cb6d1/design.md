# Design: B90

Status: agreed with the person (questions/01-designer.md).

## Goal

The `#blt-loop` section of `site/index.html` reads as one clean column: no
text that repeats the diagram, no eyebrow equal to the heading, the diagram
lines up with the text, and nothing goes past the window edge from 320 px up.
Both install places give the full blt-loop install commands.

Facts from reading the code (not from a render; no browser on this machine):

- `.loop-section` gives the content 1120 px; `.loop-diagram` is `width: 100%`
  (1120 px); `.loop-figure figcaption` is max 850 px; `.loop-lead` 620 px;
  `h2` 700 px; `.loop-details` and `.loop-install` 700 px. The top border of
  `.loop-install` is a visible 700 px line under a 1120 px diagram.
- `.code-block code` has no `white-space` rule, so the new lines of the
  `#install` block fold into one run of text. `overflow-x: auto` on
  `.code-block` is only in the `max-width: 760px` media rule.
- `.loop-install-command` is a `<p>` with 20 px code: the line
  `git clone https://github.com/EntropyLogix/Billet` (48 characters) is
  wider than 280 px, so at 320 px it would go past the edge.

## Decisions

Agreed with the person:

1. One content column of max 850 px for the whole section, on the same left
   edge as the other sections. The diagram, `.loop-details` and
   `.loop-install` (with its top border) are the full column width; text
   paragraphs keep max 700 px for reading; `.loop-lead` keeps 620 px.
   Reason: the diagram and the border line end at the same right edge, and
   850 px keeps the diagram text readable (node text about 17 px, labels
   about 15 px).
2. The figcaption goes. Its text becomes `<desc id="loop-diagram-desc">` in
   the outer `<svg>`, and the `<svg>` gets
   `aria-describedby="loop-diagram-desc"`. The `<figure>` stays.
3. Eyebrow of the section: `blt-loop`.
4. The install part of the section shows the commands in the same dark
   `.code-block` look as `#install`. Every `.code-block` keeps its line
   breaks (`white-space: pre`) and scrolls inside itself
   (`overflow-x: auto`) at every width. This fixes the folded lines of
   `#install` too; the person put the fix in B90.

## Views and states

Static page; no loading, empty or error states.

Wide (more than 760 px), top to bottom, all left aligned, column max 850 px:

```
blt-loop                                  <- eyebrow
Review loop for coding agents             <- h2
Each role runs in its own agent session. ...   <- lead, max 620 px
+---------------------------------------------+
| diagram (loop-wide), full column width       |
+---------------------------------------------+
Run the whole loop with
/blt-loop work ID
Supported agents: ...
Handoffs, audit reports and decisions ...
Read loop/README.md ↗
---------------------------------------------  <- border, full column width
INSTALL BLT-LOOP                          <- eyebrow
Requirements: blt, git, jq, and a POSIX shell. On Windows, use Git Bash or WSL.
+---------------------------------------------+
| git clone https://github.com/EntropyLogix/Billet
| Billet/loop/install.sh                       |
+---------------------------------------------+
```

Narrow (760 px and less): the same order; the diagram is `loop-tall`; the
column is the window width minus 40 px. At 320 px the code blocks scroll
inside; the page has no side scroll.

`#install` block, after the Cargo form:

```
# Cargo
cargo install --locked blt

# Optional: blt-loop, the review loop
git clone https://github.com/EntropyLogix/Billet
Billet/loop/install.sh
```

The comment line uses `<span class="muted">` like the other comments.

## Texts

- Section eyebrow: `blt-loop` (was "Review loop for coding agents").
- Heading, lead, details, install eyebrow and requirements line: no change.
- `#install` new lines: exactly as in the block above (fixed by the issue).
- Install commands in the section: exactly
  `git clone https://github.com/EntropyLogix/Billet` and
  `Billet/loop/install.sh` (no comment line above them, because the
  eyebrow "Install blt-loop" already says it).
- `<desc>` text (not visible), the old figcaption in plain words:
  "Person starts /blt-loop work ID. The supervisor brings questions and
  decisions to the person. The supervisor passes work through optional
  Designer, Architect and Contract audit roles, then Developer, Auditors,
  Lead and Closer. Contract audit returns to Designer or Architect for another
  audit, 3 by default. Lead returns to Developer for another round, 3 by
  default."

## Interactions

No new interactions. Code blocks scroll sideways inside themselves when the
window is too narrow. Text in code blocks can be selected and copied line by
line.

## Accessibility

- Diagram: `role="img"`, `aria-labelledby="loop-diagram-title"`,
  `aria-describedby="loop-diagram-desc"`; the `<desc>` holds the full flow.
- Code blocks: contrast as now (#e8edf7 and #8e9ba8 on #172027).
- No text below 12 px at 320 px except inside the diagram, as now.

## Open questions

None.
