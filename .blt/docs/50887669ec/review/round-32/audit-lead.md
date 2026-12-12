# Audit: B129, round 32 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD 27af55f8fe19, diff 1e3b57007ece,
untracked 6b3164f8f928). Stage 8 (archive), fix round for D1 and D2 of
round 31. Base: the stage 7 commit `27af55f` (QB). The untracked part is
the same as in round 31, so `src/loop/archive.rs` and the archive goldens
did not change.

## Findings

None.

## Verified claims

- Gates (run by the lead): `git diff --check`, `cargo fmt --check`, `cargo
  clippy --locked -q --all-targets -- -D warnings` and the same for
  `x86_64-pc-windows-msvc` passed; `cargo test --locked -q` and `cargo
  +1.89 test --locked -q` passed (blt-loop 13, library 23, cli 465,
  loop_golden 26 each).
- D1 and D2 of round 31: done. Probe with 20 calls (`status`, `report`,
  `navigate`, `config --show`, `fingerprint`, `flow`, `design`, `arch`,
  `audit` open, in review and `--extra`, `dev`, `close` with one and two
  IDs, `archive`, `invoke`) in five folders (main checkout, its subfolder,
  linked worktree, its subfolder, linked worktree of a bare repository)
  for eight kinds of `git`: normal; no `-z` (exit 129); `--git-dir` fails;
  both of these; `--git-common-dir` fails; both `rev-parse` calls fail;
  `--git-dir` gives empty output; `--git-dir` is killed. 800 cases; exit
  code, stdout, stderr and files of the hand-off and of the binary were
  compared with the script of `v1.5.0`. After the parts that must differ
  (the random `claim_id` of `arch`, the path of the skill folder in
  `archive`) the only difference is the line `Killed` (see "Not
  findings").
- D1, all commands: `cargo test --locked --no-fail-fast` with a `git` first
  on `PATH` that refuses `worktree list -z`: all 465 cli and 26
  loop_golden tests pass. One library test fails there (see "Not
  findings"). `report` also uses the changed lookup
  (`src/loop/report/proof.rs:366`): with this `git`, its tests pass, and
  three of them fail when the fallback is removed.
- D1, tests: `tests/cli.rs:23143` compares exit code, stdout and stderr of
  the shell, the hand-off and the binary for `status`, `close` and `dev`,
  and the handoff file in the main checkout. `tests/cli.rs:23234` checks a
  real failure of `worktree list`: one error line, no second call.
  `locate_linked_worktree_uses_main_checkout_ending_in_newline` and the
  eight `loop_git_*` tests pass.
- D2, tests: `tests/cli.rs:23192` checks `Root:`, the document in the main
  checkout and none in the linked worktree.
- Mutants in a copy, all caught by the tests of D1 and D2: no fallback;
  the old `git_dir.is_some()` condition; fallback list split on NUL; Git
  usage text shown; second call after every failure; list error hidden;
  `-z` never used. No other point has a new test.
- Contract notes: the header printed no `Contract notes:` line.

Not findings:

- When a signal kills `git`, the 1.5.0 shell prints `Killed`; the port
  does not. It is text of the shell about a failed command, not of Git or
  blt-loop (E1). Exit code, stdout and files are the same.
- `locate_linked_worktree_uses_main_checkout_ending_in_newline` fails with
  a Git that has no `worktree list -z`. Only `-z` can show such a path, and
  1.5.0 refuses there. The test needs a newer Git, as D1 of round 31 says.

## Not verified

- D1 with a real Git older than 2.36: only with the stub.
- The goldens on macOS and Windows (D1 of round 29): no push and no CI
  (note of 2026-12-12 00:33:55). The CI run of the stage 8 commit shows it.
