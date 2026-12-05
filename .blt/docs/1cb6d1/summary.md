# Archive: B90

## Work

The `#blt-loop` section of the site is one left-aligned 850 px column, and the diagram lines up with the text. The long figcaption is gone; its words are a `<desc>` of the diagram for screen readers. The eyebrow is `blt-loop`. The section and the `#install` block give the blt-loop install commands (`git clone https://github.com/EntropyLogix/Billet`, `Billet/loop/install.sh`). Every `.code-block` keeps its line breaks and scrolls inside itself. Only `site/index.html` and `site/styles.css` changed.

## Decisions

- 850 px column, not 700 px: at 700 px the diagram text gets too small.
- Eyebrow `blt-loop`, not a copy of the heading.
- Install commands in the same dark code block as `#install`, with no comment line.
- The code block line-break fix is part of B90: without it the new install step folds into one line.
- The `<desc>` keeps the figcaption words with no change.

## Rejected points

- The coral box-shadow of `.code-block` goes 9 px past the 850 px column: a shadow is not an element box, there is no side scroll, and it stays in the section padding.

## Commits

2ae073c Fix the blt-loop section layout and add the loop install step

## Full documents

Full documents commit: 4e21cf44159c186185285cc156d9b8ceff56ef20
git show '4e21cf44159c186185285cc156d9b8ceff56ef20:.blt/docs/1cb6d1/design.md'
git show '4e21cf44159c186185285cc156d9b8ceff56ef20:.blt/docs/1cb6d1/questions/01-designer.md'
git show '4e21cf44159c186185285cc156d9b8ceff56ef20:.blt/docs/1cb6d1/review/round-01/audit-lead.md'
git show '4e21cf44159c186185285cc156d9b8ceff56ef20:.blt/docs/1cb6d1/review/round-01/decision.md'
git show '4e21cf44159c186185285cc156d9b8ceff56ef20:.blt/docs/1cb6d1/review/round-01/handoff.md'
git show '4e21cf44159c186185285cc156d9b8ceff56ef20:.blt/docs/1cb6d1/sessions.jsonl'
