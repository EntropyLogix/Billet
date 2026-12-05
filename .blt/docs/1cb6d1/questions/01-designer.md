# Questions: designer, B90

## Question

The draft design is in `.blt/docs/1cb6d1/design.md`. Please say yes, or give
another choice, for each point:

1. **Layout.** One column of max 850 px for the whole `#blt-loop` section,
   on the same left edge as the other sections. The diagram and the top line
   of the install part are the full 850 px; paragraphs stay max 700 px for
   reading. (Other choice: 700 px column for all; the diagram text is then
   smaller, about 14 px.) Recommended: 850 px.
2. **Eyebrow** of the section: `blt-loop`. Recommended: yes.
3. **Install part of the section.** The commands
   `git clone https://github.com/EntropyLogix/Billet` and
   `Billet/loop/install.sh` in the same dark code block as `#install`,
   scrolling inside at narrow widths, with no comment line (the eyebrow
   "Install blt-loop" and the requirements line stay). Recommended: yes.
4. **Line breaks in `#install`.** From reading `site/styles.css`, the
   `#install` code block has no `white-space` rule, so its lines fold into
   one run of text. I propose `white-space: pre` and `overflow-x: auto` on
   every code block, so the new optional step shows as lines. Is this fix
   in B90? Recommended: yes.
5. **Screen reader text.** The old figcaption text goes into `<desc>` with no
   change of words. Recommended: yes.

## Answer

 1. Yes, 850 px.
  2. Yes.
  3. Yes.
  4. Yes, the fix is in B90.
  5. Yes.
