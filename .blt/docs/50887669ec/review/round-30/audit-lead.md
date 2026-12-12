# Audit: B129, round 30 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 27af55f8fe19, diff c59aec8b8a2e,
untracked 6b3164f8f928), also after all lead runs (`blt-loop status
B129`). Stage 8 (archive), fix round for D1-D4 of round 29. Base: the
stage 7 commit `27af55f` (QB).

## Findings

### lead-1 (P3) Git's error line for a damaged branch ref is gone

- Kind: forced failure
- Where: `src/loop/issue.rs:123` (`locate`), `src/loop/close.rs:463`.
- Problem: 1.5.0 `locate` (lines 303-308) runs `git symbolic-ref -q
  --short HEAD`, `git rev-parse --git-dir`, `git rev-parse
  --git-common-dir` and `git worktree list` and shows their stderr. The
  port runs no `symbolic-ref` in `locate` and hides the stderr of the
  other calls. The closer also hides the stderr of `symbolic-ref` in the
  worktree (1.5.0 line 3072). So, when the file of the current branch is
  empty or damaged (for example after a power loss), the port does not
  show the cause. Exit code, stdout, files and all other lines are the
  same. This is the rule of lead-4 of round 29, in calls which that
  finding did not name; E1 is not for Git. The `locate` code is from
  stage 1, so every ported command that finds the registry has it.
- Reproduce: in a repository with one commit and a registry, run
  `: > .git/refs/heads/main`, then `status B1`. 1.5.0: stderr `fatal: No
  such ref: HEAD`. Hand-off and binary: empty stderr. Same for `archive`,
  `archive --finish`, `close`, `audit`, `dev`, `design`, `report`,
  `navigate` and `config --show`. For the closer: empty
  `.git/refs/heads/b1` of the worktree branch, then `close B1` in the main
  checkout: 1.5.0 shows the line before `the code of B1 is not on the
  branch the handoff names`; the port does not.
- Expected: the same stderr as 1.5.0.

## Verified claims

- Gates (run by the lead): `git diff --check`, `cargo fmt --check`,
  `cargo clippy --locked -q --all-targets -- -D warnings` and the same for
  `x86_64-pc-windows-msvc` passed; `cargo test --locked -q` and `cargo
  +1.89 test --locked -q` passed (cli 457, loop_golden 26 each).
- D1, Git text: the Ubuntu and macOS log of CI run 48846250762 differs
  from the goldens only in the erase line, the `Disable this message`
  hint and `# ` in `Could not apply`. `git_rebase_stderr`
  (`tests/loop_golden/normalize.rs:388`) removes these three and nothing
  else; only the rebase calls of `branch-gates` and `conflict` use it.
  `close/forms`: Git v2.56.1 `setup.c:943` still has `invalid gitfile
  format`, the text of the new recipe.
- D1, recording: the lead recorded `close/`, `archive/` and
  `audit/review-archive*` again from `v1.5.0` in a copy; every
  `expected.json` is the same.
- D1, normalize error: test `normalization_failure_shows_call_output`
  checks the exit code and both streams. The handoff says that the next CI
  log must show the Windows cause; the decision of round 29 allows this.
- D2: `archive/no-summary-final-lf` is recorded and skips only the macOS
  shell. Probe: 19 forms of the last lines of `summary.md` (no line break,
  CR, NUL, a second `git show` line, other text last) in `--finish`,
  `close` with one and two IDs, and `audit`: same as 1.5.0.
- D3: each of the eight mutants fails its named test.
- D4: probe with each of seven objects removed (commit, root tree, three
  document trees, document file, `closed` tree) in eight calls of
  `archive`, `--finish`, `close`, `audit` and `status`: same exit code,
  stdout, stderr and files as 1.5.0.
- Other probes (1.5.0 script, hand-off, binary): 24 kinds of damaged or
  unusual repository in eight calls, and each Git call of these commands
  made to fail. Differences: lead-1 and the point in "Not findings".
- Mutants in a copy, all caught: A14, A15, A17, A21, A24, A27, A36, A38;
  D2 (last line read); D4 (tree errors hidden; no `archive commit failed`
  line); D1 (no stderr in the normalize error; cleanup that also removes
  `Next:`). No other point has a new test for behavior.
- Contract notes: the header printed no `Contract notes:` line.

Not findings:

- When a stub makes `git rev-parse --git-common-dir` fail in `close`,
  1.5.0 goes on with an empty path and Git prints one more line, `fatal:
  not a git repository: '<random folder>/commit'`. The port stops before
  that. D4 of round 29 fixed the result for this case (the refusal line),
  and the port gives it. No damaged repository in the probe gave this case.
- In the failure runs, a stub for `rev-parse HEAD` gives different results
  because the port asks `rev-parse -q --verify HEAD`. With a HEAD that
  cannot be read, both refuse with the same lines.

## Not verified

- The close and archive goldens on macOS and Windows, and the cause of the
  Windows failures: no push and no CI in this round (note of 2026-12-12
  00:33:55). The next CI run shows it.
- The cleanup of the rebase text with a real new Git: here is Git 2.43.0.
  Checked against the texts in the CI log only.
