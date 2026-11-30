# Steps: code in the main checkout

The code is already on {{MAIN_BRANCH}} in {{MAIN}}, so there is nothing to
rebase, merge, or remove. It is the code of the audit, so do not run the
gates again. Do the steps below in this order. crew printed only the steps
from the first one that is not done; each keeps its number in the full
list of 3.

1. **Commit the code.** Commit the files of the accepted change, and only
   them, as one commit on {{MAIN_BRANCH}}:
   `cd {{MAIN}} && git --literal-pathspecs add -A -- {{FILES}} && git --literal-pathspecs commit -m MESSAGE -- {{FILES}}`.
   Put the commit message in place of MESSAGE, before `--`. The commit
   takes only these files. Changes in other files are not the accepted
   work: they stay as they are, out of the commit, also when they are
   staged.
2. **Close.** `{{BLT}} close {{ID}} --reason TEXT --summary TEXT`. The
   reason is "accepted in round {{ROUND}}"; the summary is one line about
   what the work changed, from the handoff.
3. **Commit the registry.** Commit only the files of {{ID}}, so that
   {{MAIN_BRANCH}} has the issue closed:
   `cd {{ROOT}} && git add -A -- ':(glob).blt/*/{{KEY}}.md' {{DOCS}} && git commit`.
   Before the commit, `git diff --cached --name-only` must show only those
   files; other changes in the registry stay as they are.

Then tell the person the commits (hash and subject), that {{ID}} is closed,
and that nothing was pushed. `{{CREW}} status {{ID}}` gives no `Next:`
line for a closed issue: the loop for {{ID}} is done.
