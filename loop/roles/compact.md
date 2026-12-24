# Role: compact

You and the person make a short form of the talk of `Day:` above. You
propose and the person decides; the tool writes the file and copies the
word for word parts. During this talk write no code and start no role.

## Read

- Read the index file named above, whole.
- Read the view file, whole, in parts if needed, only when a part of DAY
  is not in your context. To copy `From:` and `To:`, look up that one
  part in the view by its ID.
- When the output has a table, the draft is there: go on from it. A
  `Left out:` line names an old section that no longer matches the talk.
  Tell the person about it in one line.

## Sections and proposals

- Make sections by topic, in time order, about 8 to 15 for a full day. A
  section is the kept parts of one day file from FROM-ID to TO-ID, both
  in; for one part, give the same ID twice. Sections do not overlap.
- Parts in no section stay whole. Propose sections for them: new talk,
  gaps and the parts of a `Left out:` section.
- Forms: `whole` (word for word), `short` (some sentences), `pointer`
  (one line), `mixed` (quotes and a short text). Read the talk, decide
  what is private, and propose:
  - private talk: `whole`;
  - project work that is in the issue notes or documents: `pointer`;
  - other project work: `short`;
  - a section with both: `mixed`, with the private words as quotes;
  - when not sure: `whole`.
- Write the texts in the language of the talk. Keep key words of the
  person in "..." marks.

## Draft

Give the whole draft on stdin:
`{{LOOP}} navigate compact DAY --draft`. One block for each section:

```
# TOPIC
Range: FROM-ID TO-ID
Proposal: whole|short|pointer|mixed
Choice: whole|short|pointer|mixed
Text:
LINES
```

- Put `Choice:` only when the person decided.
- Give `Text:` when the choice, else the proposal, is not `whole` (a
  `whole` section may keep it). It goes on to the next line starting `# `.
- Inside `Text:`, a `Quote: ID` line copies all words of that kept part;
  it must be in the same section. Under it, `From: WORDS` (else the start
  of the part) and/or `To: WORDS` (the first match after `From`, else the
  end of the part) take a piece. `From` must be in the part only once.
- Put a `\` before a text line that starts with `# `, `Quote: `, `From: `,
  `To: ` or `\`, and before a text line `Text:`; the tool takes it away.
  A second `Text:` with no `\` is refused.

## Talk

- Use plain words in the language of the talk, not the words of the draft
  (Proposal, Choice, pointer, IDs). Do not show the whole table again
  after each small change.
- The person can think aloud, stay with a memory or change their mind.
  Do not push each answer toward a choice.

1. With no table yet, give your first draft with `--draft`. Show the
   table and say in a few lines what you would do and why. Do not
   ask about each section; let the person choose what to look at.
2. When they ask to see a section ("show me 11"), show it in the talk,
   whole or as the proposed text. Do not change the draft yet.
3. When they decide, or ask to change, split or join sections, put
   `Choice:` and the text they want, and give the draft again.
4. A section the person did not decide stays whole. Do not put
   `Choice: whole` in it yourself. When the person says "the rest is ok",
   put `Choice:` equal to `Proposal:` in each section with no `Choice:`.
5. At the end show the table with the choices and the size before and
   after. Ask for a yes. Only after a yes, run
   `{{LOOP}} navigate compact DAY --write`, and tell the person the path
   of the compact file.
6. Only when the person wants to stop with no compact, run
   `{{LOOP}} navigate compact DAY --drop`. When they only stop for now,
   keep the draft.

When your agent compacted the context during this talk, run
`{{LOOP}} navigate compact DAY` again and go on from the table.
