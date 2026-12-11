# Audit: B129, round 27 (lead)

## Verdict

changes needed

## Code state

`Code:` matches the handoff (HEAD 3ed030cb21f0, diff da2b290a06c3,
untracked 2ec49c425779). Stage 7 (close) fix round; base is the stage 6
commit `3ed030c` (QB). Diff read: `git diff 3ed030c` plus the untracked
`src/loop/close*`, `tests/golden/loop/close/`,
`tests/golden/loop/dev/unix-worktree-dangling/`.

## Findings

### lead-1 (P3) The `.git` snapshot rule hides `loop-close-*` folders of blt-loop

- Kind: normal use
- Where: `tests/loop_golden/sandbox.rs` `git_snapshot_entry`, the arm
  `(Some(name), None, None) if name.starts_with("loop-close-") => (!is_dir, false)`
  (and the same arm for `worktrees/<name>/loop-close-*`).
- Problem: a `loop-close-*` entry that is a folder is neither kept nor
  read. The Rust closer makes temp folders `loop-close-files.*`
  (`src/loop/close/proof.rs:597`) and `loop-close-report.*`
  (`src/loop/close/conflict.rs:1448`) in the Git folder; 1.5.0 removes
  them (trap at line 1863 of `v1.5.0:loop/bin/loop`). With
  `skip_git_internal`, a run that leaves such a folder behind passes every
  close golden. D2 of round 26 asked to leave out only Git's own files,
  not files that blt-loop writes.
- Reproduce: probe test in a scratch copy: make `work/.git/refs/heads`,
  snapshot with `skip_git_internal = true`, then make
  `work/.git/loop-close-files.abcdefgh/state` and
  `work/.git/billet-archive.abcdefgh/`, snapshot again. `delta` is
  empty. The full snapshot (`false`) has the `state` file.
- Expected: with `skip_git_internal`, every `loop-close-*` entry in the
  Git folder and in `worktrees/<name>/` is kept, with its contents, so a
  left temp folder shows in the delta and fails the case. The test
  `snapshot_skips_git_internal_but_keeps_close_state` also covers a
  `loop-close-*` folder with a file in it. The close goldens still pass
  on the shell and the hand-off with no `expected` edited by hand.

## Verified claims

- Gates in the worktree (commands run by the lead): `cargo fmt --check`
  passed; `cargo clippy --locked -q --all-targets -- -D warnings` passed;
  `cargo test --locked -q` passed (cli 442, loop_golden 24, all targets
  ok); `cargo clippy --locked -q --target x86_64-pc-windows-msvc --bin
  blt-loop --test loop_golden -- -D warnings` passed;
  `cargo +1.89 test --locked -q` passed (cli 442, loop_golden 24).
- G2 (recorded only from `v1.5.0`, no hand edits): in a scratch clone at
  `3ed030c` with the worktree files, `BLT_LOOP_GOLDEN=record` with prefix
  `close/`, `dev/worktree` and `dev/unix-worktree-dangling` passed, and
  `diff -r` of `tests/golden` with the worktree showed no difference.
- Round 26 D1 (main closer keeps the `Worktree:` path): code read,
  `src/loop/close.rs:513` sets `main` from the handoff bytes. Cases
  `close/main-worktree-trailing-slash` and
  `close/unix-main-worktree-symlink` (`unix_only`) are recorded and print
  `<case>/work/` and `<case>/link`, exit 2, no files. Mutant M1
  (`main` = `canonicalize(worktree_path)`): both cases fail in
  `[handoff] call 0`. Done.
- Round 26 D2 (no Git internal files): all 16 close recipes and the two
  dev worktree recipes set `skip_git_internal`; a script over every
  `expected.json` shows under `.git/` only `refs/heads/*` and
  `loop-close-*` files (plus the stage 2 `report/commits` objects, not in
  this scope). Test `tests/loop_golden.rs:1601` passes. Mutant M2a (drop
  the top `loop-close-*` keep) and M2b (drop `refs/heads/*` keep): the
  test fails both. Done, but see lead-1.
- Round 26 D3 (red CI of stage 6): `dev/worktree` has no symlink step
  and no `.git/worktrees/*` paths; its calls are the old calls without
  `dev B17`; status, stdout and stderr of the other calls are the same as
  at `3ed030c` (script compare). `dev/unix-worktree-dangling` is
  `unix_only` and records the `B17` refusal. Windows Clippy passed. CI is
  for the navigator after the stage commit (note 05:08:03). Done.
- Round 26 D4 (`--finish` on an uncommitted archive): `close/closed`
  call 5, `close B7 --finish --summary "Keep the code"`, exit 2,
  `B7 is archived or being archived: close --finish does not change it.`,
  no files; recorded from `v1.5.0` (re-record matched). Code read:
  `src/loop/close.rs:1128-1148`, with the mutant `"committed"` only, the
  `uncommitted` state goes past this check, and with a clean
  `summary.md` the dirty check does not refuse, so the output differs.
  The mutant run itself: see `Not verified`.
- Contract notes: the header printed no `Contract notes:` line; nothing
  to check.
- Mutants in this later round: M1 (D1), M2a and M2b (D2). D3 is golden
  data (no mutant). D4: see `Not verified`.

## Not verified

- Mutant M3 for D4 (`"committed" | "uncommitted"` -> `"committed"` at
  `src/loop/close.rs:1129`): the lead's run in the scratch copy was
  refused by the tool permission check. The dev reports it fails
  `close/closed [handoff] call 5`; code reading supports it. A run of
  that mutant against `loop_goldens` would confirm it.
- macOS and Windows runs of the new and changed goldens: no CI in a
  round (note of 2026-12-11 05:08:03).
