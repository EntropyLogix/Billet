# Design: B85

## Goal

The site presents both parts of Billet at the top level: the file-based issue
tracker and blt-loop, the review loop for coding agents. The new content fits
the current plain HTML and CSS page, uses the current visual language, and
works without a request to another host.

## Decisions

- Keep the existing hero, tracker workflow and install content. Update the
  hero copy and metadata so the tracker and review loop have equal visibility.
- Add a full-width blt-loop section after the tracker workflow and before the
  install section.
- Use the heading text `Review loop for coding agents`.
- Use the install eyebrow text `Install blt-loop`.
- Draw the complete loop as one inline SVG in the page. Do not load an image,
  font or diagram from another host.
- Keep the diagram readable on a phone. It may reflow through CSS, but its
  labels and arrows stay part of the SVG and remain visible.
- Keep the page static. There is no client-side data, loading request or form
  in this section.

## Views and states

### Page header and hero

The page keeps the existing wordmark and navigation. The hero lead names both
parts of Billet in one sentence:

`Billet is an issue tracker and review loop for people and coding agents.
Issues are plain Markdown files in your repository, with a workflow for
dependencies, claims, reviews, and history.`

The hero action remains `Install Billet`. The current release link remains
`View releases`.

The document metadata uses these exact values:

- `<title>Billet — issue tracker and review loop for coding agents</title>`
- Description: `Billet is a file-based issue tracker and review loop for
  people and coding agents.`
- `og:title`: `Billet — issue tracker and review loop for coding agents`
- `og:description`: `A file-based issue tracker and review loop for people
  and coding agents.`

### blt-loop section

Place a full-width section with the current page's paper and muted-panel
colours. Give it the id `blt-loop` so links can target it.

Text mock-up:

```text
Review loop for coding agents
Review loop for coding agents

Each role runs in its own agent session. A supervisor runs the loop and asks
the person only for decisions.

                    [inline loop diagram]

Run the whole loop with

/blt-loop work ID

Supported agents: Claude Code, Codex, Devin and Antigravity. Each role uses
its own model and effort from a profile.

Handoffs, audit reports and decisions stay as files in .blt/docs/.
```

The section has one explanatory copy block and one diagram figure. The
diagram is full width within the section container. On narrow screens the
copy stays above the diagram and the SVG uses the available width without
horizontal page scrolling.

The diagram contains these labelled nodes:

- `Person`
- `Supervisor`
- `Designer (optional)`
- `Architect (optional)`
- `Contract audit (optional)`
- `Developer`
- `Auditors`
- `Lead`
- `Closer`

The main path runs from the person to the supervisor, through the optional
preparation roles, then developer, auditors, lead and closer. The arrows show
these two return loops:

- `Contract audit` returns the contract to `Designer` or `Architect`.
  The return arrow is labelled `up to 3 contract audits`.
- `Lead` returns work to `Developer`. The return arrow is labelled
  `another round, 3 by default`.

The person connection is labelled `questions and decisions`. A separate
person-to-supervisor action is labelled `person starts /blt-loop work ID`.
The diagram also labels the optional preparation path and the handoffs to make
the order understandable without relying on colour.

### Install link

The blt-loop section includes one link labelled `Read loop/README.md`. It
points to the repository's `loop/README.md` page on GitHub and opens in the
same tab, matching the existing repository links.

### Static states

- Success/default: all copy, the command, the link and the SVG are present.
- Empty: not applicable. The section has no data source and must not hide its
  explanatory copy.
- Loading: not applicable. Do not add a spinner or delayed rendering.
- Error: not applicable. If a browser cannot render the SVG, the adjacent copy,
  command and link still explain the loop and the text labels remain in the
  document.

## Texts

Use these exact new or changed visible texts:

- Hero lead: `Billet is an issue tracker and review loop for people and
  coding agents. Issues are plain Markdown files in your repository, with a
  workflow for dependencies, claims, reviews, and history.`
- Section eyebrow: `Review loop for coding agents`
- Section heading: `Review loop for coding agents`
- Section lead: `Each role runs in its own agent session. A supervisor runs the
  loop and asks the person only for decisions.`
- Command label: `Run the whole loop with`
- Command: `/blt-loop work ID`
- Agent line: `Supported agents: Claude Code, Codex, Devin and Antigravity.
  Each role uses its own model and effort from a profile.`
- Files line: `Handoffs, audit reports and decisions stay as files in
  .blt/docs/.`
- Documentation link: `Read loop/README.md`
- Install eyebrow: `Install blt-loop`
- Install body: `Requirements: blt, git, jq, and a POSIX shell. On Windows,
  use Git Bash or WSL.`
- Install command: `loop/install.sh`

Diagram labels and loop-limit labels are defined in the section design above.
The command is shown as a code element and is not changed into a shell script
with extra flags.

## Interactions

- The existing `Install Billet` link still targets the main install section.
- The documentation link targets the repository's `loop/README.md` file.
- The command is selectable text. Do not add a copy button or JavaScript.
- The SVG has no hover-only meaning and no pointer interaction. Arrows and
  labels are always visible.
- The section can be reached by an in-page `#blt-loop` link if navigation
  later adds one. No new navigation control is required for this issue.

## Accessibility

- Use a semantic `section` with `id="blt-loop"`, one `h2`, paragraphs,
  a `code` element for the command, and a normal link for documentation.
- Wrap the SVG in a `figure` with a visible caption or adjacent text that
  states the loop order. Give the SVG a concise accessible name and a
  descriptive text alternative that includes both return loops, their limits,
  the person connection, and the `work` command.
- Keep all node names and arrow labels as real SVG text, not CSS-generated
  content. The text alternative must remain useful when SVG is unsupported.
- Use a viewBox and responsive width so the diagram scales to the container.
  Do not set a fixed height that causes clipping on small screens.
- Preserve keyboard focus for the documentation link. The diagram itself is
  informational and does not receive focus.
- Keep text and line colours at the existing page contrast levels. Do not use
  colour alone to distinguish optional roles or the two return loops.
- Respect the existing mobile breakpoint. The section must not create
  horizontal overflow or require pinch-zoom to read its labels.

## Open questions

None. The person chose the heading, install label and full-width diagram. The
remaining copy follows the facts in `loop/README.md` and `loop/SKILL.md`.

