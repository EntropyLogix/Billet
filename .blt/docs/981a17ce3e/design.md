# Design: B224

Read: `loop/roles/navigator.md`, `loop/roles/invoke.md`, `loop/README.md`
(Navigator), `loop/SKILL.md`, `src/loop/help.rs`, `src/loop/navigate.rs`,
`src/loop/navigate/{views,edits,commit,model}.rs`.

## Goal

An unclear idea becomes one clear choice, or a clear "no", in a short talk.
The person answers one question at a time and can often say only "yes". The
tool keeps the result and finds it later. Old results stay out of the
navigator's context.

## Decisions

1. **The label is always `CHAPTER.TOPIC`**, also in notes without chapters.
   Why: a file can outlive its chapter, and the file name always has both.
2. **A bare TOPIC means the current chapter** (`general` without chapters).
   Other commands refuse a bare topic in notes with chapters; the brainstorm
   commands do not. Why: the contract says so.
3. **Files decide, not chapters.** `show`, `close`, `reopen`, `remove` and a
   save that replaces an open brainstorm look only at the files, so they also
   work after the chapter is closed, renamed or removed.
4. **The start refuses when the first save would refuse** for a missing or
   closed chapter: no open brainstorm, and the chapter is not there or is
   closed. Why: else the person loses a talk that cannot be saved.
5. **The start works while notes are paused**, with a `Paused:` line. Why: it
   is a read; the agent must tell the person before the talk.
6. **The ID of a brainstorm is its DATE with the number ending**
   (`2026-12-20`, `2026-12-20-2`). Every row prints it in the form that DATE
   takes. `2026-12-20` means only the file with no number.
7. **The head gives topic, chapter and date; the file name must agree.** Why:
   `2026-12-20-general.api-2.md` can be the second `api` or the first
   `api-2`. Only the head tells. A name is taken if any file has it.
8. **Paths are relative to the notes directory** (`brainstorm/FILE.md`), as in
   the `Not committed:` line. Why: short, and true on another machine.
9. **"The notes with the name TOPIC" means an exact name**: chapters with this
   name and topics with this name in any chapter, with their state. Other
   related notes: the role text uses `find`.
10. **The order of rows is newest first**; on the same date, the larger number
    first; then by label.
11. **Only the five headings are checked**, in order. Their content, other
    headings and text between them are kept as given. Why: the tool keeps
    order; the role text keeps quality.
12. **A close summary follows the topic rule**: one line, 1 to 150 characters.
    `reopen` drops it, as for a topic.
13. **A brainstorm file that the tool cannot read** stops the brainstorm
    commands and `find`, and the message names it. It does not stop
    `navigate` and `navigate load`: they count only good files. Why: one bad
    old file must not block the whole session.
14. **The talk has a limit**: after 8 questions the agent shows the state and
    asks if the person wants to go on. Why: a talk with no end is the main
    risk of this kind of command.
15. **"I don't know" is an answer**: the proposed answer becomes a named
    assumption. Why: the talk must not stop on it.

## Views and states

`LOOP` below is the name blt-loop prints for itself. `PATH` is
`brainstorm/FILE.md`. `WHEN` is DATE with the number ending.

### Row

One form in all lists:

```
- brainstorm general.pricing (2026-12-20; open): brainstorm/2026-12-20-general.pricing.md
- brainstorm general.pricing (2026-11-02; closed 2026-11-05): brainstorm/2026-11-02-general.pricing.md: One price for all; B240
```

The closing summary is at the end of a closed row in the start, in
`--history` and in refusals. `find` prints the row without it.

### File

```
<!-- blt-loop navigator v2 -->
# Brainstorm pricing

Chapter: general
Date: 2026-12-20
State: open

## Question
...
```

Closed: `State: closed 2026-12-22: SUMMARY`. `Date:` is the date of the first
save, without the number ending. The tool writes these lines; the text from
standard input follows after one empty line. Empty lines at its start and end
are cut; the file ends with one line break.

### Start: `navigate brainstorm TOPIC`

```
Role:  brainstorm
Root:  /home/ann/shop
Topic: general.pricing
Notes: ~/shop/.navigator

--- open brainstorm ---

<the whole file, with its head>

--- closed brainstorms ---

- brainstorm general.pricing (2026-11-02; closed 2026-11-05): brainstorm/2026-11-02-general.pricing.md: One price for all; B240

--- notes with this name ---

- chapter pricing (open)
- topic general.pricing (open)
- topic release-1.pricing (closed by chapter release-1)

--- instructions ---

<loop/roles/brainstorm.md>
```

- Empty part: `- none`. All three parts are always there.
- Paused: after `Notes:` comes the line that `navigate` prints,
  `Paused: since DATE (end with LOOP navigate resume)`.
- The state words of the notes are those of `find`.
- It writes no file, also not the mark that the start output was printed.

### List: `navigate brainstorm`

```
Open brainstorms:
- brainstorm general.pricing (2026-12-20; open): brainstorm/2026-12-20-general.pricing.md
Closed: 3 (list: LOOP navigate brainstorm --history)
```

- None open: `- none` under `Open brainstorms:`.
- None closed: the last line is `Closed: 0`.
- `--history` prints, in place of the last line, `Closed brainstorms:` and the
  closed rows, or `- none`.

### Find: `navigate find TEXT`

Searches the label, the closing summary and the text below the head, not the
head lines (else `find open` gives every file). Each file that matches gives
one row without its summary, after the rows of the other notes. No option
prints more: for the full text there is `show brainstorm`.

### Line in `navigate` and `navigate load`

After `Work contract:`, only when at least one is open:

```
Brainstorms: 2 open (list: LOOP navigate brainstorm)
```

A second `load` in one session prints no start output, so also not this line.

### Edits: success

| Command | Output |
|---|---|
| `--save`, new file | `Brainstorm general.pricing added: PATH` |
| `--save`, replaced | `Brainstorm general.pricing updated: PATH` |
| `close brainstorm` | `Closed brainstorm general.pricing WHEN` |
| `reopen brainstorm` | `Reopened brainstorm general.pricing WHEN` |
| `remove brainstorm` | `Removed brainstorm general.pricing WHEN.`, then the Git line of `remove` |
| `show brainstorm` | the file as it is |

Each edit then ends as other edits do (`Not committed:` line, or the commit).
Commit subjects: `Add`, `Update`, `Close`, `Reopen` or `Remove`, then
`brainstorm general.pricing WHEN`.

## Texts

### Refusals

All start with `blt-loop: `, go to standard error and end with exit code 2.
Existing texts stay for: notes not made, bad chapter or topic name, missing or
closed chapter, paused notes, bad summary, usage.

No heading (the first one missing in the order; the `after` part is not there
for `## Question`):

```
the text has no line "## Choice" after "## Options".
It needs these headings in this order: ## Question, ## Options, ## Choice, ## Open points, ## Next.
Next: correct the text, then run LOOP navigate brainstorm general.pricing --save again
```

Empty input: `the text on standard input is empty.` and the last two lines
above. Input that is not UTF-8: `the text on standard input is not UTF-8.`
A wrong order gives the first message: the heading is not after the one before.

No brainstorm with this label (`show`, `close`, `reopen`, `remove`):

```
there is no brainstorm general.pricing in ~/shop/.navigator.
Next: LOOP navigate brainstorm --history
```

No file with this DATE:

```
there is no brainstorm general.pricing with DATE 2026-12-19.
<rows of this label>
Next: LOOP navigate show brainstorm general.pricing DATE
```

More than one fits and no DATE (`show` and `remove`: all files of the label;
`reopen`: the closed ones; `Next:` names the command that was run):

```
more than one brainstorm general.pricing fits; give DATE.
<rows that fit>
Next: LOOP navigate remove brainstorm general.pricing DATE
```

Bad DATE: `"20.12" is not a DATE: give YYYY-MM-DD or YYYY-MM-DD-N, for example 2026-12-20-2.`

Close with none open: `brainstorm general.pricing is already closed.`

Reopen with one open:

```
brainstorm general.pricing is already open: PATH.
Next: LOOP navigate close brainstorm general.pricing SUMMARY
```

Two open files of one label (possible only by a hand edit or a Git merge), in
the start, `--save`, `close` and `reopen`:

```
more than one brainstorm general.pricing is open:
<rows>
Next: ask the person which one stays open; in the others, change the State line to "State: closed DATE: SUMMARY"
```

Bad file in `brainstorm/` (head not valid, name and head differ, or not a
plain file):

```
the file ~/shop/.navigator/brainstorm/x.md was not made by blt-loop.
Next: correct its head or move it out of brainstorm/, then run the command again
```

Only names that end in `.md` and do not start with `.` are read.

### Usage

Add to the `navigate` usage, after `find TEXT`:

```
brainstorm [--history] | brainstorm [CHAPTER.]TOPIC [--save] | show brainstorm [CHAPTER.]TOPIC [DATE] | close brainstorm [CHAPTER.]TOPIC SUMMARY | reopen brainstorm [CHAPTER.]TOPIC [DATE] | remove brainstorm [CHAPTER.]TOPIC [DATE]
```

`show brainstorm` and `show brainstorm --history` with nothing more keep their
meaning of today: a topic with the name `brainstorm`.

### loop/roles/navigator.md

One item at the end of `In the talk`:

```
- When the person asks for brainstorming, also in words, run `{{LOOP}}
  navigate brainstorm TOPIC` (or `CHAPTER.TOPIC`) and do what it prints.
```

### loop/SKILL.md

One item in the **Exceptions** list, after `blt-loop navigate`:

```
- `blt-loop navigate brainstorm TOPIC`, you lead this talk: do what its
  output says.
```

### loop/roles/brainstorm.md

The full file:

````
# Role: brainstorm

You lead a talk with the person about `Topic:` above. The goal is one clear
choice, or a clear "no"; not a long list of ideas. During the talk write no
code and start no role. TOPIC below is the name in `Topic:`.

## Before the first question

1. Read the open brainstorm and the notes named above
   (`{{LOOP}} navigate show TOPIC`). Search the notes for the main words
   (`{{LOOP}} navigate find TEXT`). Read the code, issues and documents that
   the idea touches. Do not ask what you can check.
2. Read a closed brainstorm (`{{LOOP}} navigate show brainstorm TOPIC DATE`)
   only when its summary matters for this talk.
3. If there is an open brainstorm, go on from its open points. Ask a settled
   point again only when a new fact changes it.
4. If the output has a `Paused:` line, say first that the result cannot be
   saved until the person agrees to `{{LOOP}} navigate resume`.
5. Say in at most 3 lines how you understand the problem and what you found,
   with the source. Ask the first question in the same message.

## Questions

- Ask one question, then wait. Give your proposed answer and its reason, so
  that "yes" is a full answer. Example: "Who needs this first? I propose: only
  the navigator, because the other roles have no long talks. Yes?"
- Ask first the question whose answer can change or stop the most. The usual
  order:
  1. The problem: what is wrong now, for whom, how often? Ask for one real
     case.
  2. The need: what happens if we do nothing? Is there already something that
     is good enough?
  3. The goal: how will the person see that it works?
  4. The limits: cost, time, and what must not change.
  5. The choice between options.
- Skip what the person, the notes or the code already answered. Take the next
  question from the last answer, not from the list.
- When an answer is not exact ("better", "faster"), ask for an example or a
  number.
- When an answer does not agree with the code, a note or an earlier answer,
  show both and ask which one is true.
- When the person does not know, take your proposed answer, call it an
  assumption, and go on.

## Question the idea

- Find the assumption that the idea needs most. Say it, and check it yourself
  if you can.
- If the work is not needed, or a smaller step gives most of the value, say so
  with the reason before you show options. If the person wants to go on, go
  on; return to it only with a new fact.
- Do not agree only to please, and do not object only to object.

## Options

When the problem, the goal and the limits are clear, show 2 or 3 options that
are really different; "do nothing" can be one. For each, in one or two lines:
what it is, what it gives, its cost, its largest risk. Advise one, with the
reason and what would change your mind. Ask for the choice.

## Stop

Stop asking when one of these is true:
- the choice is clear and no open question can change it;
- the person says so;
- only a test or reading can answer what is left: make it an open point;
- the last two answers changed nothing.

After 8 questions, give the state in 3 lines and ask if the person wants to go
on.

Then show the result in this form and ask only if you may save it. If the
person corrects it, show the changed part and ask again. Save only after a yes.

```
## Question
The problem, for whom, and one real case.
## Options
- NAME: what it is, cost, risk, why it was chosen or not.
## Choice
What and why, and its assumptions. With no choice: "none yet" and why.
## Open points
- What is not known, and who or what can answer it. Or "none".
## Next
The first step. Or "none".
```

Keep it short, with results and not the talk, in the language of the notes.
Keep the headings as they are. Write no secrets or personal data. A save
replaces the whole text of an open brainstorm, so keep what is still true.

```
{{LOOP}} navigate brainstorm TOPIC --save <<'END_OF_RESULT'
...
END_OF_RESULT
```

## After the save

1. Record each decision and open thread in the notes
   (`{{LOOP}} navigate decide` and `open`) with the printed path of the file.
2. If there is work to do, propose an issue: title, what must change, when it
   is done. Add it only after the person's yes.
3. When each open point is done, or is in an issue or a thread, run
   `{{LOOP}} navigate close brainstorm TOPIC SUMMARY`. SUMMARY is the choice
   and the issue, at most 150 characters, so that nobody must read the file.
4. Tell the person in one line what you saved and recorded. Then go back to
   your role from before the talk.
````

## Interactions

1. The person says "let's brainstorm pricing". The navigator runs the start
   command. The agent reads, says what it found and asks question 1.
2. The person answers, often "yes". Each message has one question.
3. The agent shows options, then the result, and asks to save.
4. After the yes: save, notes, issue proposal; close when nothing is open.
5. On a later day the same start prints the open brainstorm and the talk goes
   on from its open points. After a close, the start prints only its row.

Order of checks in `--save`: arguments, pause, notes directory, name, files and
chapter, then standard input. A refusal never leaves a new file or a changed
one.

## Accessibility

- Plain text, no colour and no signs that carry meaning alone: the state is
  always a word.
- One record on one line, so a screen reader and `grep` can read it. Parts
  have the same `--- name ---` lines as `navigate`.
- Questions work on a phone: short message, one question, "yes" is enough.

## Open questions

None.
