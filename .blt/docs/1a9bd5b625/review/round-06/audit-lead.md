# Audit: B131, round 06 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: `HEAD 64968eb482fe673c811e1dbe49c1fd7ef1c38482 diff 3b8ac72f2c37 untracked e69de29bb2d1`.
Read the worktree diff from its merge base with `main`. The probes did
not change the worktree.

## Findings

### lead-1 (P1) A bad loop file gives a false CI timeout or a shell error

- Where: `loop/bin/loop:3476-3497,6132-6133,6233`.
- Problem: `jq` reads zero or more JSON values. An empty or blank file
  sets the wait to an empty value, which the shell uses as zero. Two
  objects set the wait to two lines, which shell math cannot use.
- Reproduce: In a copy, use the `Fork` receive fixture with an open pull
  request on the current base and green CI for its head. Write an empty
  `loop.json` and run `receive 7 --no-audit`. It stops with `did not
  finish in time`. Write two lines, each `{}`, and run it again. It
  stops with `Illegal number: 1800` and no verdict or next step. Both
  runs exit 2 and do not merge. A file with only blanks gives the
  same false timeout as an empty file.
- Expected: Reject a present loop file unless it has one valid JSON
  object. Show a loop file error before starting the CI wait. A
  missing file or one valid object with no wait value uses 1800.

### lead-2 (P3) A bad wait value has no receive verdict

- Where: `loop/bin/loop:3585-3588,3614-3616,6132-6133`.
- Problem: This new stop uses the general loop file refusal, which
  prints `Next:` but no `Verdict:`. The receive skill asks for both
  (`loop/SKILL.md:55-60`).
- Reproduce: In the same fixture, set `loop.json` to
  `{"receive":{"ci_wait_seconds":0}}` and run `receive 7 --no-audit`.
  It exits 2 with the right wait value error and a `Next:` line, but no
  `Verdict:`.
- Expected: Keep the cause and the next step, and print
  `Verdict: not merged`.

## Verified claims

- Round 05 D1: `loop_receive_stops_for_safety` checks the bad number
  and all four pull request stops in both modes (`tests/cli.rs:27660-27718`).
  It fails if the retry drops `--audit-only`. The test at
  `tests/cli.rs:28285-28289` checks the separate take command.
- Audit only: the fixtures check findings, verdicts, and no push, CI
  approval, merge or comment (`tests/cli.rs:28262-28368,28374-28438,
  28623-28638`). Tests fail if audit only pushes a renumber candidate
  or falls through to the comment path. The output checks are text
  checks and need no mutant.
- Saved audit: the tests fail if recall is off, if the patch fallback
  is off, or if recall ignores a new author head, contract or patch
  (`tests/cli.rs:28308-28347,28441-28523,28538-28697,28702-28767`).
  The same tests check that a skip or refusal does not count. The
  case at `tests/cli.rs:26814-26846` uses a report from the pull
  request and still runs the local audit.
- One renumber: the tests check the new commit count and the author's
  edits, also with a replayed or old renumber (`tests/cli.rs:28771-28789,
  28931-29000`). The replay test fails if receive keeps the prior
  renumber.
- No audit: checked the skip line and merge record, no audit sessions,
  green CI for the pushed head, and stops for failed CI, a protected
  path, workflow changes, and `blt check` (`tests/cli.rs:29006-29113`).
  Tests fail if no-audit ignores the early failed CI stop, workflow
  stop or registry check. The protected path reads the same check as
  a plain take (`loop/bin/loop:4597-4599,6142,6162`).
  `loop/SKILL.md:55-60` needs the person's request in this session.
- CI wait and local main: the fake clock checks 1800 and the file
  value (`tests/cli.rs:29119-29209`), but did not cover lead-1. The
  `Main:` lines and the merge record are checked at
  `tests/cli.rs:26800-26813,28228-28231`. These are configuration and
  text checks; no mutant is needed.
- In all, 12 mutants in a copy failed their target tests. `sh -n
  loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`,
  and `cargo clippy --quiet --locked --all-targets -- -D warnings`
  passed. `cargo test --quiet --locked` and `cargo +1.89 test --quiet
  --locked` each passed 349 tests. The format check did not write
  files. No contract note ID was listed.

## Not verified

No live GitHub or macOS run. The tests and probes used local stubs.
