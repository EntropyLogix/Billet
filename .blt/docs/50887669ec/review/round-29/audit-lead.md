# Audit: B129, round 29 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 27af55f8fe19, diff 187d94276831,
untracked 21ac0eb3fd30), also after all lead runs (`blt-loop status
B129`). Stage 8 (archive), first-round audit (QA); base is the stage 7
commit `27af55f` (QB). Read: the diff of `loop/bin/loop`, `src/loop/`,
`tests/`, all of `src/loop/archive.rs`, and `v1.5.0` lines 3169-4004.

## Findings

### lead-1 (P1) CI of the stage 7 commit is red on 3 systems

- Kind: normal use
- Where: CI run 48846250762 (commit 27af55f), test `loop_goldens`:
  `tests/golden/loop/close/{branch-gates,conflict,forms}` and, on Windows,
  every `close/*` case that names a commit.
- Problem: (1) Ubuntu (Git 2.56.1) and macOS: three cases keep Git's own
  text, which is not the same in each Git version: the erase line after
  `Rebasing (1/1)`; the hint `Disable this message with ...` and `# ` in
  `Could not apply ...`; `gitfile does not point to a valid repository`
  in place of `not a git repository: <base>/missing`. The shell run fails
  too, so the port is not the cause. (2) Windows: `close/forms` has the
  same `gitfile` text, and 11 cases (`branch`, `branch-empty`,
  `branch-gates`, `conflict`, `gitlink`, `main`, `main-empty`,
  `main-gates`, `mismatch`, `refusals`, `registry`) stop with `call 0
  normalize[0]: rule commit anchor not found`. This error does not print
  what the call gave, so the log does not show the cause.
- Reproduce: `gh run view 48846250762 --log-failed`. The three cases did
  not change this round (`git diff HEAD -- tests/golden/loop/close/`).
- Expected: the close goldens pass with each Git version of CI and on
  Windows (Done when 5; note of 2026-12-11 21:05:37). The note came after
  the handoff, so the developer could not know it.

### lead-2 (P2) A summary with no line break at its end is accepted

- Kind: normal use
- Where: `src/loop/archive.rs:209` (`archive_shown`), used by
  `archive --finish` and `close`.
- Problem: 1.5.0 on Linux does not read the last line of `summary.md` when
  the file does not end in a line break, and refuses. The port reads it
  and goes on: `--finish` removes the documents, `close` makes the commit.
  E1-E6 do not allow this difference. An agent often writes a file with
  no line break at its end, so this is normal use.
- Reproduce: archive a closed issue with one document, write a good
  `summary.md` whose last line is the `git show` line, remove the last
  line break, run `archive --finish B1`.
  1.5.0: exit 2, `blt-loop: the summary of B1 has no git show line that
  gives the saved bytes of .blt/docs/100000000a/old.md`. Hand-off and
  binary: exit 0, `B1: archived`. Same for `close B1` after the line break
  is removed later: 1.5.0 exit 2, the port commits.
- Expected: the 1.5.0 result, with a recorded golden for both commands.

### lead-3 (P2) Eight behavior points have no test that catches a mutant

- Kind: normal use
- Where: `src/loop/archive.rs`, `src/loop/status.rs`, `tests/`.
- Problem: round 28 D1 asks for a mutant that the tests catch for each
  behavior point. The handoff says that most were not run. These mutants
  change the result (seen in the probe), and no archive, close or golden
  test fails:
  - A14 `archive.rs:1329`: a hook that changes an issue file is accepted.
  - A15 `archive.rs:1591`: `close` accepts staged documents.
  - A17 `archive.rs:1641`: `close` accepts documents that Git hides
    (`--skip-worktree`).
  - A21 `archive.rs:1684`: the removed `.blt/open/KEY.md` stays out of the
    archive commit.
  - A24 `archive.rs:1464`: `update-ref` without the old commit: a commit
    made by another process during `close` is lost from the branch.
  - A27 `archive.rs:1081` area, the `seen` check of `audit`: `audit 1 b2
    B1` names B1 two times.
  - A36 `status.rs:496`: an executable document cannot be archived.
  - A38 `archive.rs:1451`: a failed `git reset` is ignored and the commit
    is made.
- Reproduce: make the change in a copy, run `cargo test --locked --test
  cli --test loop_golden`.
- Expected: a golden or CLI test fails for each of these mutants.

### lead-4 (P3) Git's own error lines are gone

- Kind: forced failure
- Where: `src/loop/status.rs:298`, `:333`, `:352`, `:404` (through
  `issue::git_run`, which drops stderr); `src/loop/archive.rs:1413`.
- Problem: when Git cannot read a tree of the documents, 1.5.0 shows
  Git's line before the refusal; the port shows only `documents of B1
  have changes that are not in a commit`, which hides the cause. E1 is
  for system tools and for lines of the shell, not for Git. `status`
  (stage 2) has the same cause. Also, when `git rev-parse
  --git-common-dir` fails in `close`, the line `blt-loop: archive commit
  failed` is missing.
- Reproduce: remove the object file of `HEAD:.blt/docs/100000000a`, run
  `archive B1 B2`. 1.5.0: three lines `error: Could not read 47204d2f...`
  before the refusal. Port: none. Same exit code, stdout and files.
- Expected: the same stderr as 1.5.0 (same rule as round 23 for a Git
  error in `status`).

## Verified claims

- Gates (run by the lead): `cargo fmt --check`, `cargo clippy --locked -q
  --all-targets -- -D warnings`, Windows Clippy, `git diff --check`
  passed; `cargo test --locked -q` and `cargo +1.89 test --locked -q`
  passed (cli 449, loop_golden 24 each).
- Round 28 D1: the forms are ported, only their hand-off is on
  (`loop/bin/loop`, test `handoff_routes_contract_review_and_archive_forms`);
  `session` stays in the shell. Not done: the mutant for each behavior
  point (lead-3).
- Probe: the same repository for the 1.5.0 script, the hand-off and the
  binary; compared exit code, stdout, stderr, files with modes, log,
  index, status and reflog. 2754 compared calls in the first set, 370 in
  the second. Differences left after sorting: lead-2 and lead-4; text of
  `mktemp`, `mv`, `awk` (E1); commit IDs and random folder names; and two
  points in "Not findings".
- First-round cases, each checked by a probe:
  - files: missing, unreadable, empty, symlink, FIFO, directory in place
    of a file, not made by the tool, ignored, large, odd names, not UTF-8;
  - a command that fails in the middle: each `git` subcommand and each
    `blt show` and `blt note` call in `archive`, `--finish`, `audit` and
    `close`, then the same command again: same state as 1.5.0;
  - parallel work: documents changed after the first check, another commit
    during `close`, lock files: same as 1.5.0;
  - the repository: submodule, nested repository, registry in a
    subfolder, linked worktree, detached HEAD, merge in progress, split or
    missing index, hooks, `autocrlf`, signing that fails;
  - the system: folders with no write permission, paths of 1000 bytes;
    other systems are under "Not verified". Letter case: not used here,
    because the keys are hex digits and the file system is Linux;
  - a stop in the middle: TERM tests `tests/cli.rs:21582` and `:21645`;
    the mutant that ignores the signal (A37) fails both.
- Mutants in a scratch copy (39). Caught by archive tests: A1-A3, A5-A13,
  A18, A22, A23, A25, A26, A28, A30, A32-A35, A37, A39. Not caught: the
  eight of lead-3. Not caught and no difference in the probe, because
  another check or `blt` refuses first: A4, A16, A19, A20, A29, A31.
  In the full run A14, A17 and A19 each had one failed session test
  (`loop_session_*`, `loop_sessions_run_agy`). These tests do not use
  archive code and the machine was under load, so they do not count as
  caught.
- Contract notes: the header printed no `Contract notes:` line.

Not findings:

- In a folder whose name ends in a line break the port finds the registry
  (E4) and then refuses `archive`, as 1.5.0 does for any path with a line
  break in it.
- With the hand-off, `close ID` of an issue with no archive prints a
  `blt: warning:` line two times (the script and the binary each read the
  issue). The binary alone prints it once; stage 14 removes the script.

Contract point for the person: see `questions/01-lead.md` (the template
path that `archive ID` prints after stage 14).

## Not verified

- The cause of the Windows failures of lead-1: no Windows here, and the
  log does not show the output of the call.
- The archive goldens on macOS and Windows: no CI in a round (note of
  2026-12-11 05:08:03). They hold no text made by Git.
- HUP and INT during `--finish` and `close`: same code as TERM, not run.
