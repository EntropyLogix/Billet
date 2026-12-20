# Contract audit: B224

## Verdict

accepted with notes

P1: 0, P2: 0, P3: 4. The contract and the design agree. Each item of "What must change" has an exact text or rule in the design, and each "Done when" line can be tested. Nothing is out of scope. The developer may start; the notes below are small choices for the developer.

## Findings

### CA1 (P3) `Notes:` line in the start output differs from the real one

- Owner: designer
- Where: design.md, "Start", example `Notes: ~/shop/.navigator`
- Problem: `navigate` prints `Notes: SHOWN (FROM)` (src/loop/navigate.rs, State::Ready). The example has no `(FROM)` part. The contract says to use the design word for word, so the two readings give different output.
- Reproduce: run `blt-loop navigate`, compare its `Notes:` line with the example.
- Expected: the start prints the same `Notes:` line as `navigate`. The developer should use the existing line and treat the example as short.

### CA2 (P3) Source of the date is not named

- Owner: designer
- Where: contract item 2 ("date of the first save"), design "File"
- Problem: UTC or local date is not said. Near midnight, a file name and a `Date:` line differ by one day between the two. Tests with a fixed date need the same source as the other notes dates (`Paused: since DATE`).
- Reproduce: save at 23:30 local time in a zone behind UTC.
- Expected: use the same date function as the other notes dates, and say so in the code or tests.

### CA3 (P3) Refusal for a bad file names one file, the contract says "the files"

- Owner: designer
- Where: contract item 4 (last line), design "Bad file in `brainstorm/`"
- Problem: the message has one path. When more than one file is bad, it is not said whether all are named or only the first. Two open files of one topic are listed in full, so the two cases differ.
- Reproduce: put two invalid `.md` files in `brainstorm/`, run `navigate brainstorm`.
- Expected: name the first by file-name order and test that; or list all. Choose one and test it.

### CA4 (P3) Missing cases at the edges of the syntax

- Owner: designer
- Where: design "Usage", role text "Before the first question" step 1
- Problem: (a) `brainstorm TOPIC --history` and `show brainstorm TOPIC --history` are not defined. Only `show brainstorm --history` is said to keep its old meaning. (b) Step 1 reads `navigate show TOPIC`, but the start also lists a chapter with the name; `show chapter` is the command for it, and the text does not say so.
- Reproduce: run each command.
- Expected: (a) usage refusal, with a test. (b) the role text may add `show chapter` for a chapter row; this changes the role text, so keep it short.

## Sources

- `cd /config/workspace/Billet && blt show B224`, `.blt/docs/981a17ce3e/design.md`, AGENTS.md.
- src/loop/navigate.rs (header output at about line 1315, `show`, `close`, `reopen`, `remove` and `find` dispatch at about line 1759), src/loop/help.rs (`NAVIGATE_USAGE`), loop/roles/navigator.md (sections, `{{LOOP}}`), loop/SKILL.md (Exceptions list).
- Checked: `close topic` is written with the word `topic`, so `close brainstorm ...` does not clash with a topic named `brainstorm`; `show` takes one argument for a topic, so `show brainstorm TOPIC` is free.

## Not verified

- The design text is not checked for Basic English word by word.
- No code was run; the checks above are by reading.
