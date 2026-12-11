# Audit: B129, round 25 (lead)

## Verdict

accepted

## Code state

Matches the handoff, before and after the audit (`blt-loop fingerprint` in
the worktree): HEAD `4159bd2`, diff `3d8b1b394d7f`, untracked
`2269a4b4d3a1`. Audited: D1 of round 24 (`src/loop/fingerprint.rs`,
`src/loop/status.rs:598-640`, four new golden cases), and the gates and all
goldens for the whole stage 6 diff since `4159bd2`.

## Findings

None.

## Verified claims

- Round 24 D1: done. `code_state` (`src/loop/status.rs:619-626`) prints
  `blt-loop: not inside a git repository` only when the Git lookup fails.
  Checked by a probe: the 1.5.0 script (`git archive v1.5.0 loop`), the
  hand-off and the Rust binary, each with `status B3`, `status B3 1`,
  `audit B3` and `audit B3 --extra`, on 22 shapes of the recorded
  worktree. Compared: exit code, stdout, stderr without the shell error
  lines (E1), and the bytes of all files in `.blt`.
  - Same in 21 shapes: good repository; mode 000, 111, 444 and 333;
    `.git` with mode 000; Git top folder missing, a file, with mode 000,
    with mode 111, and another folder; no Git; bare; no commit; broken
    `.git` file; broken index; parent folder with no permission; symlink;
    dangling symlink; subfolder; a file in place of the folder.
  - Different in one, as E4 allows: the Git top folder name ends in a line
    break. Rust prints the fingerprint of that folder; 1.5.0 cannot
    enter it.
- The four new cases: `written`, with a good reason (the 1.5.0 result has
  a shell `cd:` line, E1). The expected exit code, stdout, stderr and
  files agree with the probe. The permission cases are `unix_only` (G5).
- Mutants in a copy, with `--test loop_golden`; all 5 are caught:
  - no entry to the worktree prints the line:
    `{status,audit}/unix-review-worktree-permission`;
  - a missing top folder prints the line, and no check of the top folder:
    `{status,audit}/review-worktree-missing-top`;
  - no permission check: `{status,audit}/unix-review-worktree-permission`;
  - a failed lookup prints nothing: `status/review-worktree-no-git`,
    `audit/review-worktree`.
- Recorder: `BLT_LOOP_GOLDEN=record` in a clone with tag `v1.5.0` changed
  no file.
- Gates, run here, all pass: `cargo fmt --all -- --check`;
  `cargo clippy --locked --all-targets -- -D warnings`; the Windows Clippy
  command; `cargo test --locked` and `cargo +1.89 test --locked` (496
  tests each); `sh -n loop/bin/loop`; `git diff --check`.
- The direct `fingerprint` command: `run` is not in the diff.
- No stage 7 code: the hand-off has only the `dev` and `audit` review
  forms as new commands.
- First-round cases and mutants for the rest of stage 6: done in rounds 23
  and 24, not repeated.
- `Contract notes:`: none were printed for this round.

## Not verified

- macOS and Windows runs: by the note of 2026-12-11 05:08:03 the lead
  checks no CI. The CI run after the stage commit shows it, also for the
  new `review-worktree-missing-top` cases on Windows.
- A main checkout directly under `/` (see round 23): this account cannot
  write to `/`. A run in a container with a repository at `/app` would
  show it.
