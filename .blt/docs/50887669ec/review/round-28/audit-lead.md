# Audit: B129, round 28 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 3ed030cb21f0, diff 5e308700bd4e,
untracked 2ec49c425779), also after all lead runs (`blt-loop status
B129`). Stage 7 (close) fix round; base is the stage 6 commit `3ed030c`
(QB). Diff read: `git diff tests/loop_golden/sandbox.rs` and the test
`tests/loop_golden.rs:1600-1667`; the other files of the stage diff did
not change this round (handoff; `git status` shows the same file list as
round 27).

## Findings

None.

## Verified claims

- Gates in the worktree (commands run by the lead): `cargo fmt --check`
  passed; `cargo clippy --locked -q --all-targets -- -D warnings` passed;
  `cargo test --locked -q` passed (cli 442, loop_golden 24, all targets
  ok); `cargo +1.89 test --locked -q` passed (cli 442, loop_golden 24);
  `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin
  blt-loop --test loop_golden -- -D warnings` passed; `git diff --check`
  passed.
- Round 27 D1 (keep `loop-close-*` folders and files): code read,
  `tests/loop_golden/sandbox.rs:345-363` (`git_snapshot_entry`). With
  `skip_git_internal`, a `loop-close-*` entry as the first part under the
  Git folder, or as the third part under `worktrees/<name>/`, is kept and
  read to the end (folder and contents); `refs/heads/*` files are kept;
  every other Git entry is left out and not read. The test
  `snapshot_skips_git_internal_but_keeps_close_state`
  (`tests/loop_golden.rs:1600-1667`) makes `loop-close-files.test/state`
  in `.git` and `loop-close-report.test/parts/state` in
  `.git/worktrees/code/`, and checks the exact delta: both folders, the
  sub-folder, both files, the changed `loop-close-*` files and
  `refs/heads/main`; `logs/`, `ORIG_HEAD`, `worktrees/code/refs/` and
  `worktrees/code/index` stay out. Done.
- Mutants for D1 (in a scratch copy, separate Cargo target, only the
  test above):
  - M1: top arm `loop-close-*` -> `(true, false)` (folder kept, contents
    not read): test fails.
  - M2: `worktrees/<name>/loop-close-*` arm -> `(!is_dir, is_dir)`
    (folder entry dropped): test fails.
- The filter matches the names that 1.5.0 and the port write: `git show
  v1.5.0:loop/bin/loop | grep loop-close` gives `loop-close-index.$$`,
  `loop-close-files.XXXXXXXX`, `loop-close-main-gates-*`,
  `loop-close-gates-*`, `loop-close-report.XXXXXXXX`,
  `loop-close-conflict-*`, all in the Git folder (`--git-path`, git dir or
  common dir); the Rust code (`src/loop/close/{gates,proof,git,conflict}.rs`,
  `src/loop/close.rs`) uses the same prefixes in the same folders.
- 18 recipes set `skip_git_internal` (16 close, `dev/worktree`,
  `dev/unix-worktree-dangling`); all pass in both full test runs, on the
  shell and with the hand-off. No recipe or `expected.json` changed this
  round (handoff; same `git status` list as round 27), so no record run
  was needed.
- Q3 and QB: only the snapshot filter and its test changed; no commit,
  push, CI run or install from the branch (`git status`, HEAD still
  `3ed030c`).
- Contract notes: the header printed no `Contract notes:` line; nothing
  to check.
- Stage 7 as a whole: the first-round audit was round 26 (four changes);
  round 27 checked them; round 27 D1 is done here. No open finding is
  left for stage 7.

## Not verified

- macOS and Windows runs of the close goldens: no CI in a round (note of
  2026-12-11 05:08:03); the navigator runs CI after the stage commit.
- Mutant M3 of round 26 D4 was not run again (rejected point of round
  27; not part of this round).
