# Audit: B142, round 01 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 100b4e6, diff 1dafe2c75c00, untracked
e69de29bb2d1). `main` is still at 100b4e6. I read the work as
`git diff` in /config/workspace/Billet-b142 (all changes are not committed).

## Findings

### lead-1 (P2) SKILL.md: the escape rule lost "in the path"

- Kind: normal use
- Where: loop/SKILL.md:16
- Problem: before: "In the path, put `\` before each `\`, `"`, `$` or
  backtick. Then change a leading `~/` to `$HOME/`." After: "Put `\` before
  each `\`, `"`, `$` or backtick, then change a leading `~/` to `$HOME/`."
  The condition "in the path" was dropped. The rule now reads as if it is
  for all of the command line, `ARGS` included. The contract says the
  meaning and the rules stay the same.
- Reproduce: `git diff -- loop/SKILL.md` in the worktree.
- Expected: the sentence says again that the escaping is only for the path
  of the skill.

### lead-2 (P2) config.md: "as it is" / "as they are" dropped from the navigator and receive keys

- Kind: normal use
- Where: loop/roles/config.md:74-75 and 84
- Problem: before: the section "keeps its `navigator` key as it is"; "Keep
  the `navigator` and `receive` keys of the loop file as they are." After:
  "keeping its `navigator` key"; "Keep the loop file's `navigator` and
  `receive` keys." "Keep a key" can mean only "do not delete it"; the
  configurator may now change its value. The rule got weaker.
  loop/README.md:668 still says "keeps the `navigator` keys as they are".
- Reproduce: `git diff -- loop/roles/config.md`.
- Expected: both places say again that the keys do not change.

### lead-3 (P3) navigator.md: "yourself" dropped from making a topic

- Kind: normal use
- Where: loop/roles/navigator.md:54
- Problem: before: "make a topic yourself (...) and say it in one line".
  After: "make a topic (...)". "Yourself" said the navigator does it
  without the person's yes; now it is not clear if it asks first.
- Reproduce: `git diff -- loop/roles/navigator.md`.
- Expected: the text says again that the navigator makes the topic itself.

### lead-4 (P3) navigator.md: a second meaning in "Record it when it happens without being asked"

- Kind: normal use
- Where: loop/roles/navigator.md:68
- Problem: before: "Record when it happens, without being asked, and say it
  in one line". After the comma was taken out, "without being asked" can
  go with "happens" in place of "Record". "reply" in place of "say it"
  makes it an answer to a message, not a line after each record.
- Reproduce: `git diff -- loop/roles/navigator.md`.
- Expected: one meaning: record without being asked, and say it in one
  line.

### lead-5 (P3) navigator.md: "the person" dropped from who says yes

- Kind: normal use
- Where: loop/roles/navigator.md:29 and 49
- Problem: "Never pass an answer the person did not agree to." became
  "Never pass an unapproved answer." ("unapproved" is not Basic English,
  and it no longer says who approves). "With the person's yes, run ..."
  became "With yes, run ...".
- Reproduce: `git diff -- loop/roles/navigator.md`.
- Expected: both sentences name the person again.

### lead-6 (P3) "the repository's" dropped before AGENTS.md

- Kind: normal use
- Where: loop/SKILL.md:61; loop/roles/navigator.md:13
- Problem: "then the repository's AGENTS.md and its guidelines" became
  "then AGENTS.md and its guides"; "Read the repository rules (AGENTS.md
  and what it names)" became "Read AGENTS.md, the guides it names". The
  skill is installed for the user, so an agent can also have a user-level
  AGENTS.md; the order of rules no longer says which one.
- Reproduce: `git diff -- loop/SKILL.md loop/roles/navigator.md`.
- Expected: both places say the repository's AGENTS.md again.

### lead-7 (P3) Small wording that is less clear than before

- Kind: normal use
- Where: loop/SKILL.md:25 and 58; loop/roles/closer.md:28;
  loop/roles/receive-audit.md:6
- Problem:
  - SKILL.md:25 "the text after the skill's command" became "the text after
    the command"; the file names many commands.
  - SKILL.md:58 "write that in your loop document" became "note that in
    your loop document"; "note" is also the `blt note` command.
  - closer.md:28 "the output of the step that failed" became "the failed
    output".
  - receive-audit.md:6 "do not prove that work was done" became "prove
    nothing on their own": a wider claim than before.
- Reproduce: `git diff` of these files.
- Expected: the old meaning in each place, still short.

### lead-8 (P3) SKILL.md body lines over 80 characters

- Kind: normal use
- Where: loop/SKILL.md:16, 25, 27, 28, 30, 51, 52, 57
- Problem: before, only the code line (11) was over 80 characters; now 8
  more text lines are (83-86). The role files keep text under 80.
- Reproduce: `awk 'NR>6 && length($0)>80 {print NR": "length($0)}' loop/SKILL.md`.
- Expected: text lines wrapped under 80 characters, as before.

## Verified claims

- Scope: `git diff --name-status v1.4.4..HEAD -- loop/SKILL.md 'loop/roles/*.md' 'loop/templates/*.md' src/instructions.rs loop/bin/loop 'src/*.rs'`
  lists the same 24 files as the report. I read the v1.4.4 diff of
  src/*.rs: only `--if-hash` text and the new `NumberGap` messages; both
  are clear, so no change there is right.
- loop/bin/loop messages: 383 new message lines since v1.4.4; I read a
  sample (refuse/`Next:` lines of close, contribute, sync, navigate) and
  searched for hard words (via, ensure, prior, e.g., etc.). No problem
  found. Only `usage()` was changed; the four changes keep the meaning.
- Token counts: I ran the report's count (regex `\w+|[^\w\s]`) on HEAD and
  the worktree for the 11 changed files: all numbers match the report;
  words and bytes also went down in every file. No file grew.
- Commands, placeholders, headings: probe comparing `{{...}}`, code spans,
  `#` headings and bold labels between HEAD and the worktree in the 10
  changed role/skill files. Only changes: `**The exceptions.**` ->
  `**Exceptions.**`, `**The tools.**` -> `**Tools.**` (no code or test
  reads them now), `navigate` added to the "Always here" list of
  invoke.md, `Verdict:` added in receive-audit.md. No placeholder or
  command was lost.
- B143 names: SKILL syntax and role texts use `design`, `arch`,
  `navigate` as commands; grep for `blt-loop designer|architect|navigator`
  and `session start ID designer|architect` finds nothing; `--by navigator`
  and the `navigator` key stay as stored names.
- Two-meaning fixes in the report:
  - receive-audit.md 500 characters: correct; loop/bin/loop:6545-6560
    (`note_text`) limits each finding's note (place + problem + expected)
    to 500, not the whole output.
  - closer-main.md "the header's `Save the pass` command": correct;
    loop/bin/loop:2157-2161 prints `Save the pass:` in the header in main
    mode. "step 2" is `**Finish.**` (closer-main.md:20), and the finish
    refusal at loop/bin/loop:2932-2936 says to run close again.
  - navigator.md chapter prefix, auditing.md "case", closer.md "without
    asking", closer-branch.md "rebase conflict" / "gitlink check",
    usage "fork-only issues": read; each keeps the rule.
- invoke.md: "Run it here even if the person asks for a new session" was
  removed and `navigate` added to "Always here, also when the words say
  'in a new session'": same rule.
- Tests changed with the text: the changed assertions in tests/cli.rs
  match the new sentences; the archivist check now tests two parts. Old
  sentences are found only in old issue documents.
- Gates (run by me in the worktree): `cargo fmt --all -- --check` exit 0;
  `cargo clippy --locked --all-targets --quiet -- -D warnings` exit 0;
  `cargo test --locked --quiet` exit 0 (13 lib + 430 cli passed).
- Contract notes: the header has no `Contract notes:` line; the handoff
  says none.
- First-round cases:
  - files: not used here, because the change is text only; no file is
    made, read or removed by new code.
  - a tool failing in the middle of a change: not used here, because no
    code changed.
  - parallel work: checked: `main` is still at 100b4e6, the handoff base.
  - the repository: not used here, because no code changed.
  - the system: not used here, because no code changed.
  - a run started again or stopped: not used here, because no code changed.
- Mutants: none. All contract points are about text, documents and
  tests.

## Not verified

- Tokens are counted with a regex, not with a model tokenizer (none is on
  this machine). Words and bytes also fell in every file, so growth with a
  real tokenizer is not likely, but not proved.
- Not every one of the 383 new message lines in loop/bin/loop was read;
  a full read would confirm that none needs a fix.
