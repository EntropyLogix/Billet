# Audit: B29, round 02 (lead)

## Verdict

changes needed

## Code state

`blt-crew audit B29` reports `Code: matches the handoff` (HEAD `85142e9`,
diff `e9e66cf0098d`, untracked `e69de29bb2d1`). The code was read in the
recorded worktree `/config/workspace/Billet-b29` (branch
`b29-readme-structure`); `git status --short` there shows only ` M README.md`,
` M crew/README.md`, ` M tests/cli.rs`.

## Findings

### lead-1 (P3) crew/README.md states the client invocation forms twice

- Where: `crew/README.md:22-25` and `crew/README.md:88-92`
- Problem: Contract 2 (one source per fact). "The loop" says how each client
  starts a role (Antigravity `/blt-crew dev ID`, Codex `$blt-crew dev ID`,
  Devin `/agents:blt-crew dev ID`, a terminal `blt-crew dev ID`). The last
  paragraph of "Install" repeats the same forms in parentheses: "(`/blt-crew`
  in Claude Code or Antigravity (`agy`), `$blt-crew` in Codex,
  `/agents:blt-crew` in Devin)". The rest of that paragraph (an agent that
  picks the skill on its own runs only `status` or `flow`) is stated nowhere
  else and is not part of the duplicate.
- Reproduce: `grep -n 'agents:blt-crew' crew/README.md` prints lines 23 and 92.
- Expected: the invocation forms are stated once, in "The loop"; the
  "Install" paragraph refers to them (for example "invokes the skill
  explicitly, see [The loop](#the-loop)") instead of listing them. The
  sentence `tests/cli.rs:6967-6970` requires ("In Antigravity (`agy`), start a
  role with `/blt-crew dev ID`.") stays in "The loop".

### lead-2 (P3) crew's Windows requirement sits in Billet's "Installation details", not in crew's Install

- Where: `README.md:106-107`; `crew/README.md:67-68`
- Problem: Contract 2 (reference material in one place, crew facts with
  crew). "Installation details" of `blt` says "The crew skill uses POSIX shell
  scripts; on Windows run it from Git Bash or WSL." That is a requirement of
  crew, not of `blt`. `crew/README.md` "Install" lists "a POSIX shell" but does
  not say what to do on Windows, so a person reading the crew guide does not
  learn it, and the `blt` install details carry a crew fact.
- Reproduce: `grep -n -i 'windows\|wsl' crew/README.md` prints nothing;
  `grep -n 'Git Bash' README.md` prints line 106.
- Expected: the Windows note (Git Bash or WSL) is in `crew/README.md`
  "Install" next to the requirements and is removed from `README.md`
  "Installation details"; `README.md` "Optional: blt-crew" keeps only its
  link.

### lead-3 (P3) `flow` test does not catch internals paragraphs moved into "The loop"

- Where: `tests/cli.rs:6336-6347` (`crew_review_loop`)
- Problem: Contract 3 ("`blt-crew flow` still prints only the person's part
  of the loop"). The test rejects seven internals words (`worktree`,
  `registry`, `install.sh`, `Requirements:`, `bin/crew`, `templates/`,
  `roles/`). Moving any "Role details" paragraph that lacks those words into
  "The loop" passes the suite.
- Reproduce: in a copy of the worktree, mutant M3e (the paragraph "A round is
  one `blt review` … matches it." moved to the end of "The loop") and mutant
  M3f (the paragraph "The designer and the architect work only on `proposed`
  issues … without a design." moved to the end of "The loop"): `cargo test
  --locked --test cli` prints 47 passed for both.
- Expected: a test fails on M3e and M3f. This touches the person's round-01
  decision against README structure tests, so it is put to the person.

### lead-4 (P3) The README basics no longer show project memory

- Where: `README.md:3`, `README.md:36-52`, `README.md:216-217`
- Problem: Contract 1 (what Billet is). The pitch calls Billet an "issue
  tracker and project memory", and the old Quick start showed
  `blt remember build.cmd "cargo build --locked"` and `blt recall`. The new
  Quick start drops both; the only remaining mention in `README.md` is the two
  syntax lines in "Command reference". What `remember` and `recall` do is
  explained only in `SPEC.md:299-300` and `SPEC.md:359-360`. A reader of the
  README cannot learn the second half of the pitch. Contract 1 asks only for
  a Quick start "from `blt init` to a closed issue", so whether this is in
  scope is put to the person.
- Reproduce: `grep -n -i 'remember\|recall\|memory' README.md` prints lines
  3, 216, 217, 253, 269, 449; none explains the feature.
- Expected (if the person keeps it in scope): one or two sentences in the
  basics (for example after "Everyday workflow") say that `blt remember TOPIC
  TEXT` records a durable project fact and `blt recall [TOPIC]` reads it, with
  no other repetition.

## Verified claims

- D1: `git worktree list` (main checkout) shows `/config/workspace/Billet-b29
  85142e9 [b29-readme-structure]`; `git status --short -- README.md
  crew/README.md tests/cli.rs` in the main checkout prints nothing; the
  handoff carries `Worktree:` and `Branch:`; `stash@{0}` ("preserve parallel
  main changes during B21 fast-forward") is still there.
- D2: read `crew/README.md`: "new session for each round" once (line 27),
  "closes an issue" once (line 28), the `status ID` description and the
  "Every role ends its work with the same `Next:` line" only in "The loop"
  (lines 30-33). "Role details" keeps refusals with `Next:`, finished reports,
  reopening the lead, extra auditors and the rest of the session paragraph.
- D3: `README.md:452-461` says what crew is, that `blt` does not depend on
  it, `crew/install.sh`, the Antigravity sentence, and links to
  `crew/README.md#the-loop` and `crew/README.md#worktrees`; no loop step,
  `status` description or worktree rule remains (`git diff README.md`).
- D4: `tests/cli.rs:6325-6347` asserts the five rules and the seven absent
  words. Mutants in a copy of the worktree, `cargo test --locked --test cli`:
  - M3a, `## Worktrees` heading deleted: killed (`crew_review_loop`).
  - M3b, sentence "Start each role in a new session … for the round."
    deleted: killed (`crew_review_loop`).
  - M3d, only "The person closes an issue after the lead's decision."
    deleted: killed (`crew_review_loop`).
  - M3e, M3f: survived, lead-3.
- D5: `grep -n '^#' crew/README.md` shows `## The loop` (10), `## Worktrees`
  (35), `## Install` (65), `## Layout` (94), `## Role details` (113); no
  "section above"; "Layout" links to `#the-loop`.
- D6: `README.md:16`, `:22`, `:28` label the three blocks by platform;
  "1.89 or newer" appears once (`README.md:90`); Install spans lines 12-35.
- D7 and gates, run by me in `/config/workspace/Billet-b29`:
  `cargo fmt --all -- --check` exit 0; `cargo clippy --locked --all-targets
  -- -D warnings` exit 0; `cargo test --locked` exit 0 (11 unit, 0 main,
  47 CLI, 0 doc-tests); `cargo +1.89 test --locked` exit 0 (same counts);
  `git diff --check` no output. Counts match the handoff.
- Contract 1: `README.md` opens with the pitch (lines 3-7), `## Install`
  (12), `## Quick start` (36), `## Everyday workflow` (54), each under 25
  lines. Quick start run end to end in a fresh `git init` directory with
  `target/debug/blt` from the worktree: every command exits 0, the last prints
  `closed B1`.
- Contract 2: reference sections are `###` under `## Reference`, after the
  basics. Facts dropped from the basics survive: move journal
  (`SPEC.md:485`), agents add without `--approved` (`SPEC.md:102`),
  discussion folded into the description (`SPEC.md:112`), registry lock and
  `.blt/.move` (`README.md:296-298`). Exceptions: lead-1, lead-2, lead-4.
- Contract 3: `crew/bin/crew flow` output is byte-identical to "The loop"
  extracted with `awk` (`diff`: no output); internals follow the loop.
- Contract 4: `tests/cli.rs` changes are the heading level in
  `check_command_contract` (`tests/cli.rs:5788`) and the `flow` assertions.
  My link checker (relative paths and heading anchors, code fences skipped):
  `README.md` 7 local links, `crew/README.md` 1, none broken. Mutants:
  - M4a, `### Command reference` back to `##`: killed
    (`every_command_contract`).
  - M4d, the `blt defer` line deleted from the reference: killed
    (`every_command_contract`).
  - M4e, the Antigravity sentence deleted from `README.md`: killed
    (`readme_documents_antigravity_integration_contract`).
  - M4b (anchor `#install-details`), M4c (`blt note … [--author NAME]`),
    M4f (Quick start `--who agent-1`): survived; covered by the person's
    round-01 decision (no tests for command forms or links).
- Contract 1 and 2 mutants M1 (Quick start before Install) and M2 (a
  worktree sentence copied into the basics): survived; covered by the
  person's round-01 decision (no README structure tests).
- Subtasks: `blt tree B29` lists none.

## Not verified

- Contract 5: recorded as the person's decision in round 01; nothing new in
  round 02.
