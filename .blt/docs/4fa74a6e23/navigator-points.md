# Navigator points for B296

These points go before `architecture.md` where they differ. The developer does them, the auditors check them.

## N1 Do not make the navigator read the day again when it still has the talk (decision 11)

The person and the navigator make the compact mostly at the end of a day, before a reset. Then the navigator has the whole talk in its context, and the view of one day (Billet, 2026-12-24 at noon: 164 KB, about 90,000 tokens) would be read for nothing.

`navigate compact [DAY]` also writes an index file next to the view: one line for each kept part, `ID HH:MM KIND SIZE START`, START the first 60 characters of the words on one line, and one line for each bracket line. The last lines of the output are:

- `Read INDEX now, whole.`
- `When this talk is not in your context (another session, an older day, after a compaction), read VIEW too, whole, in parts if needed.`

Test: the index has each kept part once, in order, with the ID of the view; it is much smaller than the view.

## N2 The text of a section (role text)

- Write the texts in the language of the talk. Keep key words of the person in quotes.
- The person can ask in own words to see a section, whole or as the proposed text ("show me 11", "how do you want to shorten 7 and 8?"). Show it in the talk before you change the draft.
- Do not ask about each section. Show the table, say what you would do and why in a few lines, and let the person choose what to look at.

## N3 The first output is long too (see B301)

The read lines must not be lost when the tool of the agent shows only the start of a long output: print them before the role text and once more at the end.

## N4 The ID of a part does not hold its time (decision 2), from a trial on real talk, round 03

A command that runs in another time zone (no TZ in the environment, ssh, cron) writes the day files again with other times. The raw bytes of a part hold the heading with the time, so every ID changes and every section of a compact file falls back. Make the ID from the day file name, the kind (person, navigator, report) and the words only, not from the heading. All else of decision 2 stays (`-2` for equal parts). It must be in the first release of compact: a later change of the IDs would break the compact files that people have.

Test: a day file and a compact file made in one zone; the same day written again in a zone one hour away (no part crosses midnight): all sections match, load reads the compact.

The trial of round 03 on a copy of the real talk went well: index 34 KB, view 201 KB, a mixed section with a quote byte for byte, one changed letter refused, write, list and load as expected.
