# Audit: B129, round 22 (lead)

## Verdict

accepted

## Code state

`Code:` line: matches the handoff (HEAD 78935825feec40e5b173bea0de7681fe770e9212
diff 94524bcb236c untracked 36c4b2fc8177). Diff read against `7893582`
(the stage 4 commit, `git log -1`): `loop/bin/loop`,
`src/loop/{issue,main,status,text}.rs`, new `src/loop/contract_role.rs`,
`tests/loop_golden.rs`, new `tests/golden/loop/{design,arch,audit}/**`.
`git diff --stat HEAD -- tests/cli.rs loop/roles loop/templates loop/SKILL.md`
is empty: no CLI shim and no role or template text changed. No stage 6
code (QB, Q3).

## Findings

None.

## Verified claims

- Gates (run by me in the worktree): `cargo fmt --all -- --check` pass;
  `cargo clippy --locked --quiet --all-targets -- -D warnings` pass;
  `cargo test --locked --quiet` pass (496 tests);
  `cargo +1.89 test --locked --quiet` pass (496 tests);
  `cargo clippy --locked --quiet --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden -- -D warnings`
  pass; `sh -n loop/bin/loop` and `git diff --check` pass.
- Round 21 D1 (root of the dispatched contract audit): done.
  `loop/bin/loop` passes `BLT_LOOP_CONTRACT_ROOT=$ROOT`;
  `src/loop/contract_role.rs:75-79` uses it. Probe (real `blt` 1.5.0,
  scratch repository, `link -> .`, `BLT_DIR=link/.blt`, top folder):
  `audit B1`, `design B1` and `arch B1` through the hand-off give the
  same stdout, exit code and issue file as the `v1.5.0` script
  (`Root:  <repo>/link`, `cd <repo>/link && BLT_DIR=<repo>/link/.blt blt`);
  the only differences are the random issue ids of the two scratch
  registries.
- Round 21 D2 (goldens with `BLT_DIR`): done. `arch/relative-blt-dir`
  (`BLT_DIR=../.blt` from `work/sub`) and `audit/unix-blt-dir-link`
  (`BLT_DIR=link/.blt`) run `design`, `arch` and `audit` in a row with
  real `blt`; both `recorded`.
- Round 21 D3 (previous audit path is a folder): done.
  `audit/previous-directory`, `recorded`.
- Round 21 D4 (loop name with HOME as a link): done.
  `src/loop/issue.rs` `loop_name` now compares with `HOME` as set.
  `design/unix-home-link`, `recorded`, `unix_only`. Probe: `hlink -> hreal`,
  script at `hreal/V/loop/bin/loop`, no `blt-loop` on `PATH`; `status B1`,
  `navigate`, `config --show` and `report B1` give the `v1.5.0` bytes
  through the hand-off for `HOME=hlink`; `status B1` also for
  `HOME=hreal` (`~/V/...`), `HOME=hreal/` and `HOME=hlink/x/..` (full
  path in both). This also closes the "Not verified" point of round 21
  (`navigate`, `config`).
- G2, recorded with no edits: scratch copy with tag `v1.5.0` fetched
  from the worktree; `BLT_LOOP_GOLDEN=record cargo test --locked --quiet --test loop_golden loop_goldens -- --exact`
  over the stage 5 cases passed and changed no file of them
  (`git status`).
- Mutants (scratch copy, stage 5 goldens, hand-off mode), each caught:
  - D1 root revert (`canonicalize(current_dir)` for the dispatched
    root): `audit/unix-blt-dir-link` call 2.
  - D4 revert (`canonicalize(HOME)`): `design/unix-home-link` call 0.
  - M3 (`previous.is_dir()` -> `false`): `audit/previous-directory`
    call 0.
  - M7 (dispatched `BLT_DIR` ignored): `arch/relative-blt-dir` call 2,
    `audit/unix-blt-dir-link` call 2.
  - M11 (no `BLT_DIR=` in the printed `blt` line):
    `arch/relative-blt-dir` call 0, `audit/unix-blt-dir-link` call 0.
  - M12 (no `BLT_DIR` for `blt` calls): `arch/relative-blt-dir` call 0
    (issue file not in the delta).
  These match the handoff table.
- Points with no new mutant: the shell change of relative
  `BLT_LOOP_RUST` to an absolute path (internal hand-off variable, used
  by every hand-off golden run, which all pass); text points.
- `Contract notes:` IDs: the header lists none; the handoff says so.
- Written case `audit/linux-copy-dangling`: unchanged since round 21,
  reason in the handoff (E1). Accepted.
- CI: night mode (note 2026-12-10 21:13:50): no CI run is checked; not
  a finding.

## Not verified

- macOS and Windows runtime of the stage 5 goldens (night mode, no CI).
  A green CI run of this tree would confirm it.
