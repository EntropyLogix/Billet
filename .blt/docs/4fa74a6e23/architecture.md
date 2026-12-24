# Architecture: B296

## Goal

The navigator and the person make a shorter form of one day of talk
together. The person decides for each section by topic how it is kept:
word for word, short, one line, or mixed. The tool, not the navigator,
writes the compact file and copies every word-for-word part from the day
files, so no word is changed. `load` then reads the compact file in place
of the covered parts, and reads all other parts as now. No part of a day
is lost without a line.

## Decisions

Facts come from reading `src/loop/navigate/load.rs` (`parse_choice`,
`Loaded`, `read_talk`, `load`, `list`), `src/loop/navigate/talk.rs`
(`refresh`, `days`, `part_text`, `heading_line`, `parse`, `day_files`,
`reduced`, `words_of`, `with_old_words`), `src/loop/navigate.rs` (dispatch
of `load` and `brainstorm`), `src/loop/navigate/brainstorm.rs`,
`loop/roles/brainstorm.md`, `loop/roles/navigator.md`, `Cargo.toml` (only
`serde_json`), the B295 architecture (`.blt/docs/4039a74758/architecture.md`,
named "B295 [N]" below), the navigator notes on B296 and the contract
audit (`contract-audit.md`, findings CA1 to CA7).

1. **What a compact works on.** The reduced form of B295 [7]: kept parts
   (person, navigator in person turns, kept reports) and the bracket lines
   in place of runs. That is what `load` puts in the context, so the
   sizes before and after are the sizes `load` shows. Reports, work lines
   and notes that are not kept are only reachable through their bracket
   line, as now.
2. **Part IDs.** Each kept part of a day file has an ID: 8 lowercase hex
   characters of a 64-bit FNV-1a hash of the day file name (no directory)
   and the part's raw bytes (`Part::raw` of `talk::parse`: heading line,
   words, and the final newline when there is one). When two kept parts of
   the same day file get the same ID, the second gets `-2`, the third
   `-3`, in the order of the day file. The hash is written in the code,
   not taken from `std`, so IDs are the same on every machine and Rust
   version. A changed byte in a part gives a new ID. Only kept parts have
   IDs.
3. **Words of a part** (CA5). The words of a part are the bytes of
   `Part::raw` after the first newline (the end of the heading line),
   without one final newline when there is one. In a day file written by
   `part_text` these are the bytes of the talk text. The heading and
   its newline, and the newline at the end, are never words. Quotes
   (decision 6) take only words, and `From` and `To` are looked for only
   in the words.
4. **Section.** A section is a range of kept parts `FROM-ID TO-ID`,
   both in the same day file, the first not after the last. It holds the
   kept parts from the first to the last and the bracket lines between
   them. Sections do not overlap, do not cross day files, and are given
   in time order (decision 7 has the checks). Parts and bracket lines in
   no section are "in no section" (issue point 5).
5. **Forms of a section.**
   - `whole`: the reduced form of the range, byte for byte.
   - `short`: a text of the navigator with no quote.
   - `pointer`: a text of one line with no quote.
   - `mixed`: a text with at least one quote.
   Before the text of `short`, `pointer` and `mixed` the tool puts one
   line it makes itself: that this is a short form, the topic, the from
   and to time (HH:MM of the first and last part of the range), and the
   name of the day file with the original (name only, no directory). For
   `pointer` that line and the text are one line.
6. **Quotes** (answers the note that topics mix inside one message; CA5).
   In a text, a quote takes the words of a kept part of the same section,
   all or a piece. The navigator does not type the words; it marks them,
   and the tool copies them from the day file:
   - `Quote: ID` alone: all the words of the part.
   - `Quote: ID` with a `From: BYTES` line and/or a `To: BYTES` line
     right under it: the piece from the first byte of the `From` match to
     the last byte of the `To` match. BYTES is the rest of the line after
     `From: ` or `To: ` (one space), not trimmed, not empty. `From` must
     be in the words exactly once. `To` is the first match that starts at
     or after the start of the piece and ends at or after the end of the
     `From` match. No `From`: the piece starts at the first byte of the
     words; no `To`: it ends at their last byte. Matches are of bytes, so
     a multi-byte letter is never cut in a way that matches.
   - A `From:` or `To:` line that is not right under a `Quote:` line (or
     its `From:` line), or that is given twice for one quote, is refused.
   - In the compact file and the load file each quote is the copied
     bytes, under a heading with the part's time and kind and that it is
     a quote; when the piece does not end in a newline, one newline is
     put after it (as `reduced` does for parts). The compact file also
     keeps the ID and the `From`/`To` bytes of each quote, and the reader
     takes the copied bytes back exactly (a line in the form of a heading
     in them does not end them).
7. **Draft** (issue point 6; CA3, CA4). The navigator gives the whole
   draft with `navigate compact [DAY] --draft` on stdin. The tool checks
   all of it against the day files after this command's refresh (decision
   11). With any problem it refuses (exit 2), names every problem, and
   keeps the old draft unchanged; else it replaces the stored draft.
   Stored in `<navigator state>/compact/DAY.md` (mode 0600, directory
   0700), not in `talks/`. Form, one block per section:
   ```
   # TOPIC
   Range: FROM-ID TO-ID
   Proposal: whole|short|pointer|mixed
   Choice: whole|short|pointer|mixed
   Text:
   LINES
   ```
   - `Choice:` is there only when the person decided.
   - `Text:` and its lines: the text goes on to the next line that starts
     with `# ` or to the end; empty lines at its end are not part of it.
   - **Escape** (CA3): in a text, a line that starts with `\` is the line
     without that first `\`, and it is never a quote, `From`, `To` or
     section line. So a text line `Quote: x` is written `\Quote: x`, a
     line `# x` is written `\# x`, and a line `\x` is written `\\x`. All
     other text lines starting with `Quote: `, `From: ` or `To: ` are
     quote lines. The draft, the compact file and the draft made again
     from it keep texts in this escaped form; the load file has the
     unescaped text with the quotes.
   - The form that is checked and written is the choice, else the
     proposal. A text is needed when that form is not `whole`, and must
     fit it (decision 5). A `whole` section may keep a text in the draft;
     it is not written to the compact file.
   - Refusal: first line `blt-loop: draft refused`, then one line per
     problem, then `Next: fix the draft, then run LOOP navigate compact
     DAY --draft again`. Problem lines, each with its own test:
     - `line N: text before the first section` (a non-empty line before
       the first `# ` line)
     - `line N: unknown line` (outside `Text:`, a line that is not empty
       and not `Range:`, `Proposal:`, `Choice:` or `Text:`)
     - `line N: given twice` (`Range:`, `Proposal:`, `Choice:` or
       `Text:` twice in one section)
     - `line N: From or To not under a Quote`
     - `line N: From or To given twice`
     - `no section` (the draft has no section)
     - `section K "TOPIC": no topic` / `no Range` / `no Proposal` /
       `bad Range` / `bad Proposal` / `bad Choice`
     - `section K "TOPIC": unknown ID X`
     - `section K "TOPIC": X and Y in different day files`
     - `section K "TOPIC": X after Y`
     - `section K "TOPIC": overlaps section M`
     - `section K "TOPIC": before section M in time` (sections out of
       time order)
     - `section K "TOPIC": no Text` / `empty Text`
     - `section K "TOPIC": pointer text not one line`
     - `section K "TOPIC": quote in a short text` / `quote in a pointer
       text` / `mixed text with no quote`
     - `section K "TOPIC": quote of unknown ID X` / `quote of X not in
       this section` / `From not found in X` / `From found N times in X`
       / `To not found in X`
     K and M are numbers of sections in the draft, from 1. One changed
     letter in `From` or `To` is not found, so it is refused.
8. **Undecided sections** (issue point 2). `--write` writes a section
   without `Choice:` as `whole`. "The rest is ok" is done by the
   navigator: it puts `Choice:` equal to `Proposal:` in the other
   sections, then gives the draft again.
9. **Compact file** (issue points 3, 4, 7 and the note on pack and
   unpack). One file for each day: `<navigator state>/talks/DAY.compact.md`
   (`day_files` does not read it, because its name does not end in a
   session's file end). It is made only by `--write`. It holds, with no
   machine path:
   - the day, and for each day file it covers: the agent, the session ID,
     the day file name, and the from and to time it covers;
   - for each section: topic, range IDs, from and to time, proposal,
     choice, and for `short`, `pointer` and `mixed` the escaped text and
     each quote's ID, `From`/`To` bytes and copied bytes.
   Its exact form is for the developer, with these rules: a person can
   read it; the tool reads it back exactly; a draft made from it has the
   same sections, choices, texts and quotes (decision 10).
10. **New compact of the same day** (issue point 7; CA7). `navigate
    compact DAY` with no draft and with a compact file makes the draft
    from it. Each section of the compact file is checked as `load` checks
    it (decision 13): both range IDs in their day file in order, each
    quote still byte for byte the same as the piece the tool takes now
    from the part with its ID, `From` and `To`, and the checks of
    decision 7. A section that passes is put in the draft with
    `Proposal:` and `Choice:` equal to its choice, and its text (not for
    `whole`). A section that does not pass is left out, and the output
    has one line for it: `Left out: section K "TOPIC": REASON`. All parts
    not in a section of the new draft (before, between and after
    sections, parts of sections left out, new parts, new day files) are
    in no section: the table shows them, `load` reads them in the normal
    way, and the role text tells the navigator to propose sections for
    them. So no part is lost.
11. **Commands** (issue point 1; CA6). DAY is `YYYY-MM-DD`; with no DAY,
    today (local time, as `load --today`). Each command first registers
    the session and writes the day files again, as `load` does (B295 [6],
    [13], with its warning lines). That refresh is the one of `load`
    (it adds new talk and keeps old words, `with_old_words`); `compact`
    itself writes nothing in a day file. The IDs and checks of a command
    are those of the day files after its own refresh, so `--write`
    checks the draft again against them.
    - `navigate compact [DAY]`: prints a header (`Role:  compact`, `Root:`,
      `Day:`, `Draft:` path or `none`, `Compact file:` path or `none`), the
      `Left out:` lines of decision 10, the role text
      `loop/roles/compact.md`, the table of the draft when there is one
      (decision 12), and as last line
      `Read PATH now, whole, in parts if needed.` PATH is the view file
      `<navigator state>/compact/DAY.view.md` (0600), written again by each
      call: the reduced form of each day file of DAY (oldest first, as in a
      load file), with ` [ID]` at the end of each kept part's heading, and
      the sections of the draft marked.
    - `navigate compact [DAY] --draft`: reads the draft on stdin, checks
      it, stores it, prints the table.
    - `navigate compact [DAY] --write`: refuses when there is no draft or
      it no longer passes the checks (with the problem lines). Else writes
      the compact file (replaces an old one), removes the draft, prints
      the final table and the path.
    - `navigate compact [DAY] --drop`: removes the draft; the compact file
      stays.
    - DAY with no talk: refusal `no talk on DAY`, exit 2, with `Next:`.
      Two options, a bad date, or another word: refusal with the usage.
12. **Table.** One line per section, in time order: number, from and to
    time, topic, size before, proposal, choice (`-` when not decided),
    size after. Then one line per run of parts in no section with its
    from and to time and `in no section: loaded in the normal way`. Then
    `Before: N KB, after: N KB`. Sizes with one decimal (`0.4 KB`). Size
    before: bytes of the reduced form of the range. Size after: bytes the
    section will have in the load file with its choice, else its
    proposal. The day totals count parts in no section in both.
13. **What `load` reads** (issue points 5 and 8; CA2).
    - A day with a compact file and no `--full`: per day file, each
      section of the compact file is put in place of its range (whole:
      the reduced range; else the short-form line, the text and the
      quotes), and all else is the reduced form as now. A day file the
      compact file does not name (for example a later second session) is
      the reduced form as now.
    - Check on read: a section whose range IDs are not both in that day
      file in that order, or one of whose quotes is no longer byte for
      byte the piece taken now, is not used: its range is read in the
      normal way, and one warning line names the day, the section and the
      reason. A compact file that cannot be read or parsed: the whole day
      is read in the normal way, with one warning line.
    - Options: `--full` may be given once, before or after one of
      `--today`, `--days N`, `--day DAY`, `--all`; `--full` alone is
      `--full --all`. With `--list`, or twice: refusal with the usage.
      `--full` reads no compact file; days are read as before B296.
    - Size of a day (B295 [8]): the size of what this load reads for it.
    - Loaded days (B295 [9]): the loaded-days file keeps the form of each
      loaded day: `day YYYY-MM-DD` (read in the normal way, no compact
      file used) or `day YYYY-MM-DD compact`. Old files with only
      `day YYYY-MM-DD` keep their meaning.
      - A load with no `--full` leaves out a day loaded in either form.
      - `--full` leaves out only a day loaded in the normal way. A day
        loaded compact is read again in full; its line becomes
        `day YYYY-MM-DD`.
    - Lists of B295 [11]: a day is `YYYY-MM-DD (N KB, compact)` when it
      was or is read through its compact file, else `YYYY-MM-DD (N KB)`.
      `Loaded now`: the days of this load, in the form read now.
      `Loaded before`: days loaded before and not loaded now, in the form
      kept in the loaded-days file, with the size of that form now. `Not
      loaded`: in the form this load would read. `Total:` sums `Loaded
      now`.
    - `--list`: `YYYY-MM-DD N KB` as now, and for a day with a compact
      file `YYYY-MM-DD N KB, compact M KB` (N: in the normal way, M: with
      the compact file), then ` loaded` as now. `Total:` sums the size a
      load with no `--full` reads (M where there is a compact file).
14. **Draft notice** (issue point 6). `load` and `load --list` never read
    a draft. When drafts exist, both print, after the warning lines, one
    line per draft:
    `Draft of a compact: YYYY-MM-DD (LOOP navigate compact YYYY-MM-DD to go on)`.
    So after a compaction, the `load --days 2` of the hook shows it.
15. **Role text** (CA1). New `loop/roles/compact.md` in Basic English,
    printed by `navigate compact`, with the talk of issue point 2: read
    the view; make about 8 to 15 sections by topic for a full day; propose
    forms; give the draft; show the table; the person answers in own words
    and looks only at the sections they want; change the draft with each
    answer; an undecided section stays whole; "the rest is ok" sets the
    rest; show the final table and run `--write` only after a yes; tell
    the person the path. After a compaction during this talk: `navigate
    compact DAY` again. The proposal defaults are a rule for the
    navigator, not for the tool: the navigator reads the talk and
    decides which text is private and which is project work. Private
    talk: `whole`. Project work that is in the issue notes or documents:
    `pointer`. A section with both: `mixed`, with the private words as
    quotes. When not sure: `whole`. The tool takes any valid proposal;
    tests check only that the role text says these defaults.
    `loop/roles/navigator.md` names `navigate compact` and the draft
    notice.

## Approach

- New module `src/loop/navigate/compact.rs`: part IDs, words of a part,
  the view, the draft parser and checks, quotes, the table and sizes, the
  compact file writer and reader, and the function that gives a day's
  text for `load`.
- `talk.rs` stays the reader of day files. Give `compact.rs` what it
  needs from `parse` and `reduced` (for example the kept flags and a
  reduced form of a range of parts), without changing the reduced form
  `load` makes now.
- `load.rs`: `parse_choice` takes `--full`; the day text and size come
  from `compact.rs` when a compact file is used; the loaded-days file
  keeps the form; the draft notice.
- `navigate.rs`: dispatch `compact` as `brainstorm` is dispatched.
- `text.rs`, `help.rs`: usage and help. `loop/README.md`: the commands,
  the files, and that the compact file holds private talk and stays in the
  state directory.

## Affected code

- `src/loop/navigate/compact.rs` (new)
- `src/loop/navigate/talk.rs` (helpers for ranges of the reduced form)
- `src/loop/navigate/load.rs`
- `src/loop/navigate.rs` (dispatch)
- `src/loop/text.rs`, `src/loop/help.rs` (usage, role text include)
- `loop/roles/compact.md` (new), `loop/roles/navigator.md`
- `loop/README.md`, `README.md` if it lists navigator commands
- `tests/cli.rs` and unit tests in the new module

## Steps

1. Part IDs, words and the view file: FNV-1a, duplicate suffix, reduced
   form of a range, `navigate compact [DAY]` with header, role text and
   view. Tests: IDs stable for the same bytes, new for one changed byte,
   `-2` for equal parts; words without heading and final newline.
2. Draft: parser with the escape, checks, quotes, store, table and sizes;
   `--draft` and `--drop`. Tests: each problem line of decision 7, a
   changed letter in `From` or `To` refused, the old draft kept after a
   refusal, an escaped `Quote:`, `From:`, `# ` and `\` line kept as text.
3. Compact file: `--write`, undecided sections whole, short-form line,
   no machine path, draft removed; new draft from a compact file with
   `Left out:` lines. Tests: quotes byte for byte (multi-byte letters, a
   line in heading form, leading and trailing spaces), round trip compact
   file to draft, a section with a changed quote left out and its parts
   in no section.
4. `load`: compact days, the check on read with fallback, `--full` in
   both orders and alone, loaded forms, lists, `--list` with both sizes,
   draft notice. Tests: the coverage test (every kept part and bracket
   line of the day is in a section or read in the normal way, for a day
   with a section, a gap, a later part, and a second session not
   covered); a changed quote in a compact file falls back with a warning;
   `--full` after a compact load reads the day again in full, a normal
   load after it reads nothing new; an old loaded-days file.
5. Role text, navigator role, help, usage, README. Gates: `cargo fmt`,
   `cargo clippy -D warnings`, full tests.

## Risks and open questions

- **Reader changes.** A new reader of transcripts (as B295 decision 18
  did) can change parts, so IDs of a compact file are no longer found.
  Then the section is read in the normal way with a warning line: no word
  is lost, the short form is. A new `navigate compact DAY` keeps the
  sections that still pass.
- **Day file rewritten with an old part put back** (`with_old_words`): the
  part keeps its bytes and ID; a range may then hold one more part. This
  is accepted: the section text does not name it, but the short-form line
  names the day file and times with the original.
- **Refresh during compact** (CA6). A compact command refreshes day files
  as `load` does; only new talk is added and old words are kept. A draft
  made before a refresh is checked again on `--draft` and `--write`.
- **Size of the view.** The navigator reads the whole reduced day to make
  sections. For a large day this is as large as a full `load` of it. The
  role text lets it read in parts.
- **A compact file written after the day was loaded compact** in the same
  session is not read again by a normal `load` (the day is loaded). The
  navigator has the talk in its context then.
- **Private talk.** Compact files, drafts and views hold private talk;
  they stay in the state directory, as day files.
- **Assumptions made without the person** (the navigator notes give the
  goal): compact works on the reduced form (decision 1); quotes are
  marked, not typed (decision 6); a section stays in one day file
  (decision 4); the refresh of `load` is not a change of a day file by
  compact (decision 11); proposal defaults are for the navigator, not
  the tool (decision 15).
