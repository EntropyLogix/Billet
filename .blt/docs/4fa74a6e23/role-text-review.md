# Role text of compact: review by Neon, round 01

The developer of round 02 works these points into `loop/roles/compact.md` (and the snapshot and role text test). The navigator agrees with all of them, with these changes:

- L12-14: do NOT ask for the whole view before a quote. Write: read the view whole only when a part of DAY is not in your context; to copy `From:` and `To:`, look up that one part in the view by its ID.
- L16-18: together with D4 of the decision: tell the person about a `Left out:` section in one line and propose a section for its parts.
- Part 2 (natural talk): the text never says what the navigator must feel or how warm it must be (decision of the person: no "greet warmly" in any text). Leave out "Answer warmly first", "speak lightly" and "talk like someone who shared the day". Take only what to do or not to do, first in `## Talk`:
  - Use plain words in the language of the talk, not the words of the draft (Proposal, Choice, pointer, IDs). Do not show the whole table again after each small change.
  - The person can think aloud, stay with a memory or change their mind. Do not push each answer toward a choice.
- Keep the file as short as it is now, or shorter: use part 3.

Neon's answer (line numbers are of the text of round 01):

**1. Sentences a model can read two ways or do wrong** ([compact.md])
- [L12–14] ("this talk" means the compacting talk in L5/L85, not DAY's talk; also skips the view when earlier parts of DAY are missing or exact `From:`/`To:` copy is needed): `Read the view file whole (in parts if needed) when any part of DAY is not in your context, or before you copy From:/To:.`
- [L16–18] (`Left out:` gives no action—ignore, report, or re-section?): `Tell the person about any Left out: section; its parts stay whole unless you put them in a section.`
- [L22–24] (unclear if `TO-ID` is included or how to write a 1-part range; "loaded in the normal way" hides the result): `A section is kept parts of one day file from FROM-ID to TO-ID (both in; same ID for one part). Parts in no section stay whole.`
- [L33–36] (`short` has no proposal rule, so project work not in notes/docs falls into `whole` or `pointer`): add `- other project work: short;` after [L34].
- [L37–38] ("in quotes" clashes with `Quote:` blocks in L29/L35/L57): `Keep the person's key words in "..." marks.` (or `Use Quote: lines for key words of the person.` if tool quotes are meant).
- [L55] (unclear if `Text:` must be removed when `Choice:` changes a section to `whole`): `Give Text: when Choice: (else Proposal:) is not whole; leave Text: out for whole.`
- [L57–60] (never says `Quote:`/`From:`/`To:` go inside `Text:`, or what omitting `From:`/`To:` does): `Inside Text:, a Quote: ID line copies that kept part (must be in the same section). Under it, From: WORDS (or part start) and/or To: WORDS (first match after From:, or part end) take a piece.`
- [L69] (on a new day there is no table yet, so a model may invent one instead of running `--draft`): `1. If there is no table yet, send your first draft with --draft. Show the tool's table and say in a few lines what you propose and why.`
- [L71–75] ("before you change" invites changing right away; "each answer" triggers updates on questions too): `2. When they ask to see a section, show what they asked for (original words or proposed text) and do not change the draft yet. 3. When they decide (or ask to edit, split, or merge), update the draft with Choice: and send it again.`
- [L76–78] (models may add `Choice: whole` themselves, breaking L54; "all other sections" can overwrite earlier choices): `4. Any section with no Choice: stays whole when written (do not add Choice: whole yourself). When they agree to the rest, set Choice: to Proposal: in every section with no Choice: yet.`
- [L83] (a model may run `--drop` when the person only wants to pause for later): `6. Only when the person wants to drop the draft with no compact, run {{LOOP}} navigate compact DAY --drop. If they only pause, keep the draft.`

**2. Missing rules for a warm, natural talk**
- `Talk in the language of the talk and plain words, not draft terms (Proposal, Choice, pointer, part IDs). Do not show the whole table again after each small change unless asked.`
- `Let the person think aloud, stay with a memory, or change their mind. Answer warmly first; do not push every turn toward a choice.`
- `Talk like someone who shared the day: speak lightly about private parts (not "private talk"), offer text loosely ("Does this fit?"), and ask to write in natural words, not a stiff yes/no.`

**3. Sentences that can go without loss**
- [L6] (`DAY below is the day in Day:.`): obvious from `Day:` in L3, just like `TOPIC`, `ID`, and `WORDS`.
- [L31] (`The proposals are your rule; the tool takes any valid one.`): redundant with L3–4 and the draft syntax, and "your rule" is unclear.
- [L71] (`The person answers in own words.`): states the obvious and gives no rule; Step 1 and Step 2's examples already cover it.
