# Navigator points for B295

These points go before `architecture.md` where they differ. The developer does them, the auditors check them. All are inside contract points 10 and 15.

## N1 A notice inside a turn of the person starts no new turn (decision 4)

A background task or channel notice that comes while a turn of the person still runs (Claude Code: a `queued_command` attachment) does not change who started the turn. Else answers to the person count as reports, and `load` leaves them out. Measured on real transcripts of Billet and ZXLore: 42 navigator texts, 27,000 characters. A notice that starts a turn (a user record after the turn ended) stays as in decision 4.

Test: person, tool call, queued task notice, answer: the answer is in the load file.

## N2 The hook works from any directory (decision 14)

A navigator session often stands in another directory than its project (seen in Billet: `/config/workspace/Navigator`, `/config/workspace`, `/tmp`). Find the project by the session: the project directory that Claude Code gives to hooks (check `CLAUDE_PROJECT_DIR` in its documentation), then `cwd`, or the session ID in the `sessions` files. The instruction in the hook text must work from any directory, so it names the project directory.

Test: a navigator session whose `cwd` is outside the project gets the text.

## N3 Words of the person never go into a summary line (decision 7, last risks)

The risk "a text with a heading line" is not accepted (point 10). The text stays byte for byte in the day file, but the borders of parts must be sure, for example with the number of lines in the heading of such a part.

Test: a person text with a line `## 05:59 work: x` and words after it is whole in the load file.

## N5 Never remove a day file (answer to finding 2-2 of round 02)

Finding 2-1 is right: also a message with only an image starts a turn of the person. Finding 2-2 names a real state, but its remedy is refused. The aim of the issue is that no word of the talk is lost (decision of the person). A day file is the last copy when an agent shortens, replaces or cleans its transcript, so `load` never removes a day file and never leaves one out, also when the readable transcript no longer has that day. The person may then see an old day; that is wanted. Test: a readable transcript that no longer has a day: the day file stays byte for byte and is loaded.

The same holds inside a day: when the new text of a day would lose person or navigator parts that the old day file has, keep the old words (for example keep the old file under a name that is still loaded). Test it.
