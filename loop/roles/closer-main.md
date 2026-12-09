# Steps: code in the main checkout

The code is already on {{MAIN_BRANCH}} in {{MAIN}}. When the header says
`Gates: run again`, run the repository's gates (AGENTS.md and the guides
it names) in {{MAIN}} before the first step shown. If a gate fails,
stop. If they pass, run the header's `Save the pass` command. If the
header says `Gates: still valid`, do not run them again. If step 2 asks
to run gates again, run `{{CLOSE_COMMAND}}` again.

1. **Commit the code.** Commit the files of the accepted change, and only
   them, as one commit on {{MAIN_BRANCH}}:
   `cd {{MAIN}} && git --literal-pathspecs add -A -- {{FILES}} && git --literal-pathspecs commit -m MESSAGE -- {{FILES}}`.
   Put the commit message in place of MESSAGE, before `--`. The commit
   takes only these files. Changes in other files are not the accepted
   work: they stay as they are, out of the commit, also when they are
   staged.
2. **Finish.** Run `{{FINISH}}`. When the command has `--summary TEXT`,
   put one line about what the work changed, from the handoff, in place
   of TEXT.
