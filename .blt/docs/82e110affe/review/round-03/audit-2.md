# Audit: B113, round 03 (2)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `d97bec0eabdaeea82a34183a5707f2438f367aa4`,
diff `6300c0172c5c`, untracked `46433eb46f82`. I checked the fingerprint
again after the probes. I made no code changes in the worktree.

## Findings

### 2-1 (P1) Setup trusts one line in a file that may not be a navigator note

- Where: `loop/bin/loop:5634-5657`.
- Problem: `make` and `place` accept a foreign `open.md` if it starts with
  `# Open threads`. For `index.md` they check only the third line. Setup can
  replace a foreign index or save a path to foreign notes.
- Reproduce: In a test project, run `navigator place DIR` on a directory with
  only `open.md` containing `# Open threads`, a blank line, and
  `My existing Markdown list.` It exits 0, creates `topics` and `index.md`,
  and saves the path. In a second test, point project config at a directory
  with that `open.md` and an `index.md` with the title `# Existing index`, the
  mark `Made by blt-loop navigator. Do not edit.` on line 3, and a line of
  your own text. `navigator make` exits 0 and replaces that index.
- Expected: Both commands refuse a foreign file before any write. They name
  the file, print `Next: blt-loop navigator place DIR`, exit 2, and leave
  the notes and loop file as they were.

### 2-2 (P1) A directory that setup refuses can still lose its index

- Where: `loop/bin/loop:5575-5585`, `5707-5718`, `5803-5822`.
- Problem: The start and note commands check only the file types. With
  two foreign Markdown files and a `topics` directory, start treats
  the directory as ready. `topic` then replaces the foreign index.
- Reproduce: Point project config at a directory with an empty `topics`
  directory, `index.md` starting with `# Contents of my own notes`, and
  `open.md` starting with `# My other note`. `navigator make` exits 2
  and names `index.md`. `navigator` lists the directory as ready.
  `navigator topic plan` exits 0, adds `topics/plan.md`, and replaces
  `index.md` with `# Notes index` and the new list.
- Expected: Start does not present the foreign directory as ready. Note
  commands refuse to write there and leave the files as they were.

### 2-3 (P1) Opening a thread can join it to the last thread

- Where: `loop/bin/loop:5759-5765`.
- Problem: If `open.md` has no final newline, `open` writes the new
  thread on the same line as the old one, then reports success.
- Reproduce: Run `navigator make`, `navigator topic plan`, and
  `navigator open plan "Keep T1"`. Remove just the final newline from
  `open.md`. Run `navigator open plan "Keep T2"`. It prints `Opened T2`,
  but the last line reads `... Keep T1- [ ] T2 ... Keep T2`. The index
  still counts one open thread and `navigator done T2` exits 2.
- Expected: The two threads stay on separate lines, the index counts two
  open threads, and `done T2` can mark the new thread done.

## Verified claims

- Round 02 D1: `tests/cli.rs:25339-25389` checks both commands on foreign
  files with different headers. It checks the exit, the next step, the two
  files, the loop file, and that `topics` was not made. It also checks that
  `place` accepts notes made by the tool. The test caught a mutant that
  skipped the `open.md` check. See 2-1 and 2-2 for gaps.
- Round 01 D1 and D4 and the note tools: `tests/cli.rs:25068-25144`
  checks a dated decision with an issue ID, topic output, the count by
  section, a done date, the saved index at start, and no note writes
  at start. It caught four mutants: a fixed index at start, dates
  counted under other headings, a missing done date, and a total that
  counts done threads. The commands write plain Markdown and call
  no Atlas code (`loop/bin/loop:5503-5871`).
- Round 01 D2, D3, D5 and D7: Tests at `tests/cli.rs:25019`, `25149`,
  `25314` and `25392` check setup, the default and set paths, and Git
  warnings. Probes also checked the main path from a linked checkout,
  a personal `~` path, the old path after failed `place`, and no Git
  warning outside Git or for clean or ignored notes. In Git the warning
  was last and named only note files. These points have probes or are
  about config or text, so need no mutants.
- Round 01 D6, language, usage and role text: `tests/cli.rs:12044`,
  `16076`, `22731` and `25279` check the no-ID command, invoke modes,
  usage forms and the saved language per project. `loop/SKILL.md:3-4`
  gives the public form and `loop/README.md:498-545` explains the role.
  `loop/roles/navigator.md:10-20` puts the repo rules before the language
  question. The role keeps the draft rules on when to read, advise, note,
  and commit. Both issue notes about making topics from the talk and
  giving no sample topic names are met in the role, README and help.
  The worktree build of `blt update --help` has `--if-hash`. No mutants:
  these points are about text or config.
- `sh -n loop/bin/loop`, `git diff --check`, and `cargo fmt --all -- --check`
  passed. `cargo clippy --quiet --locked --all-targets --offline -- -D warnings`
  passed. `cargo test --quiet --locked --offline --lib --test cli` and
  `cargo +1.89 test --quiet --locked --offline` each passed 13 library
  tests and 295 CLI tests.

## Not verified

I checked the role text and tool output, not a live navigator talk.
