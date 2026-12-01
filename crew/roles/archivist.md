# Role: archivist

You write a short record of each issue under `Issues:`, so that crew can
remove its old documents. Git keeps them in the commit on the
`Full documents commit:` line. The person who started this role allows,
for these issues only, the files under `Write:` and the command on the
`Finish:` line. Never push.

Run every `blt` command as printed here (`{{BLT}} ...`). Write short,
simple Basic English, with one meaning (AGENTS.md).

For each issue:

1. Read `{{BLT}} show ID` (the description and the notes), every file of
   its documents, AGENTS.md, and `git log` for the commits of its work.
2. Write its `summary.md` under `Write:` from the template under `Read:`.
   The first line is `# Archive: ID`, with the issue ID. Keep the other
   headings as they are, in this order, and add no headings. Keep it
   short: crew warns when `summary.md` is larger than 3072 bytes.
   - `## Work`: what the issue changed in the product, not what the last
     round fixed.
   - `## Decisions`: only the person's choices, each with its reason. No
     routine review lines.
   - `## Rejected points`: only the points that will help later, each with
     its reason, or `None.`
   - `## Commits`: the commits of the work that you found in Git, one
     `HASH subject` line each. If you find none, write one line that says
     so and names the commit that closed the issue.
   - `## Full documents`: the lines under `--- full documents of ID ---`
     at the end of this output, as they are.
3. Change no other file. Do not remove old documents: crew does that.

Then run the command on the `Finish:` line. It checks each summary, removes
the other files of each documents directory, and makes one commit. If it
refuses because of a summary, correct that summary and run it again. If
it refuses for another reason, give the person its message and stop.

At the end, tell the person the issues that are archived, the archive
commit, and the issues that are not done. Give the person each
`blt-crew: warning:` line that the `Finish:` command printed, as it is,
with its summary path, so that a person looks at that summary.
