# Handoff: B29, round 02

## Summary

Round 02 implements D1-D7 of the round-01 decision. B29's changes now live in
the linked worktree `/config/workspace/Billet-b29` on branch
`b29-readme-structure` (created from `main` at 85142e9); the main checkout no
longer carries them. `crew/README.md` states each person-facing loop rule once,
"Role details" is its own `##` section, `README.md` links to crew instead of
restating its loop and worktree rules, the install commands are labelled by
platform, and the `flow` check in `crew_review_loop` now asserts the person's
rules and the absence of crew internals.

## Changes

- D1: saved the round-01 diff of `README.md`, `crew/README.md` and
  `tests/cli.rs`, created the worktree with
  `git worktree add -b b29-readme-structure ../Billet-b29 main`, applied the
  diff there (byte-identical, checked with `cmp`), and restored only those
  three files in the main checkout with `git checkout --`. Other `.blt/`
  changes and `stash@{0}` in the main checkout were not touched. The installed
  `blt-crew` (29.11) did not support linked worktrees (`blt: issue B29 not
  found`); with the person's consent it was reinstalled from the main
  checkout with `crew/install.sh`, then `blt-crew dev B29` was run in the
  worktree and recorded the `Worktree:` and `Branch:` lines below.
- D2: in `crew/README.md` "Role details", removed the `status ID` description,
  the rule that every role ends with the `Next:` line, and the sentence
  "Start each role in a new session for each round and keep that session for
  the round". Kept: refusals end with `Next:`, when a report counts as
  finished, reopening the lead, extra auditors, and the rest of the session
  paragraph. Also removed "closing an issue is always the person's decision",
  which restated the loop's "The person closes an issue after the lead's
  decision" (D2: keep in "Role details" only what the loop does not state).
  "The loop" itself is unchanged.
- D3: `README.md` "Optional: blt-crew" now says what crew is (an optional
  review skill for Claude Code, Codex, Devin and Google Antigravity), that
  the `blt` binary does not depend on it, how to install it
  (`crew/install.sh`), keeps the Antigravity sentence the test requires, and
  links to `crew/README.md#the-loop` and `crew/README.md#worktrees`. The five
  numbered loop steps, the `status` sentence, the worktree paragraph, and the
  restated install/`~/.local/bin` and "uses only statuses..." details were
  removed. `tests/cli.rs` was not changed for D3.
- D4: `crew_review_loop` (`tests/cli.rs`) keeps the comparison of `flow` with
  the README section and additionally asserts that the output contains the
  table header, "Start each role in a new session for each round", "The
  person closes an issue after the lead's decision.", "`blt-crew status ID`
  shows every round so far" and "`blt-crew flow` prints this person-facing
  loop.", and that it contains none of `worktree`, `registry`, `install.sh`,
  `Requirements:`, `bin/crew`, `templates/`, `roles/`.
- D5: "Role details" is `##`, still after "Layout" (after the loop, at the end
  of the internals); the "Layout" bullet for `bin/crew` now reads "or the
  person's part of the loop (`blt-crew flow` prints [The loop](#the-loop))".
- D6: "Install" has one line before each block: "With Homebrew, on macOS or
  Linux:", "With the shell installer, on macOS or Linux without Homebrew:",
  "With PowerShell, on Windows:". "Rust 1.89 or newer" is stated only in
  "Installation details"; Install links there with "To build from source, see
  [Installation details](#installation-details)."
- D7: all gates were run in `/config/workspace/Billet-b29` after the last
  edit; the counts below are copied from their output.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 | `git worktree list` shows `/config/workspace/Billet-b29 85142e9 [b29-readme-structure]`; `git -C /config/workspace/Billet status --short -- README.md crew/README.md tests/cli.rs` prints nothing; `git status --short` in the worktree prints ` M README.md`, ` M crew/README.md`, ` M tests/cli.rs`; `blt-crew dev B29` in the worktree printed `Worktree: /config/workspace/Billet-b29 (branch b29-readme-structure), recorded in the handoff`. |
| D2 | `grep -c 'new session for each round' crew/README.md` prints `1`; `grep -n 'Every role ends\|status ID\` shows' crew/README.md` matches only lines 30 and 33 (the loop); `grep -c 'closes an issue\|person.s decision' crew/README.md` prints `1`. `crew/bin/crew flow` output equals the round-01 loop section (`diff` against the section extracted from the round-01 file with the same `awk` as `crew/bin/crew`: no output). |
| D3 | `README.md:452-461` is the whole section; no loop step, `status` description or worktree rule remains. Link check (Python script resolving relative paths and GitHub heading anchors): `README.md local links 7 broken []`, `crew/README.md local links 1 broken []`. `readme_documents_antigravity_integration_contract` passes in the full suite. |
| D4 | `tests/cli.rs:6335` (rules present) and `tests/cli.rs:6346` (internals absent). Mutant M3a (`sed -i '/^## Worktrees$/d' crew/README.md`): `crew_review_loop` fails at `tests/cli.rs:6346` with `flow shows "worktree"`. Mutant M3b (sentence "Start each role in a new session ... after the lead's decision." reduced to "The person closes an issue after the lead's decision."): fails at `tests/cli.rs:6335` with `flow lacks "Start each role in a new session for each round"`. Unmutated: `cargo test --locked --test cli crew_review_loop` passes. |
| D5 | `grep -n '^#' crew/README.md`: `1:# blt-crew`, `10:## The loop`, `35:## Worktrees`, `65:## Install`, `94:## Layout`, `113:## Role details`; `grep -n 'section above' crew/README.md` prints nothing; `flow` output unchanged (see D2). |
| D6 | `README.md:16`, `:22`, `:28` precede the three blocks; `grep -c '1.89 or newer' README.md` prints `1` (`README.md:90`); Install is 24 lines (`## Install` to `## Quick start`). |
| D7 | See "Checks run"; 47 CLI tests in both runs, matching the decision's count. |

## Checks run

All in `/config/workspace/Billet-b29`, after the last edit:

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0.
- `cargo test --locked`: exit 0; 11 unit tests, 0 in `src/main.rs`, 47 CLI
  tests, 0 doc-tests passed.
- `cargo +1.89 test --locked`: exit 0; 11 unit tests, 0 in `src/main.rs`, 47
  CLI tests, 0 doc-tests passed.
- `git diff --check`: no output.

## Disputed

None. Note on D3: the Antigravity sentence is kept in `README.md`, as the
decision allows; it is the only crew-loop fact left there.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b29
Branch: b29-readme-structure
Fingerprint: HEAD 85142e906ba4cd909415366ed471200d9c647187 diff e9e66cf0098d untracked e69de29bb2d1
