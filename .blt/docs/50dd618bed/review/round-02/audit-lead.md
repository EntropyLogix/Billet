# Audit: B121, round 02 (lead)

## Verdict

accepted

## Code state

`Code:` matches the handoff (HEAD c4b13672eaf0, diff bc5a4246e162, untracked e69de29bb2d1).

## Findings

None.

## Verified claims

- Round 01 items D1 to D4 (lead-1 to lead-4): each has a new test in `tests/cli.rs`
  (19494, 39521, 39579, 39627). All four pass when run alone.
- Mutants, in a copy outside the repository with a clean target dir (each run only the point's test):
  - D1: drop `&& base.get(path) != Some(oid)` in `src/loop/close/git.rs`: test fails (tests/cli.rs:8656).
  - D2: `set_nested_skip` returns `Ok(true)` at once: test fails (tests/cli.rs:39553).
  - D3: overlap refusal off in `src/loop/receive/preflight.rs`: test fails.
  - D4: issue-key guard off in `preflight.rs`: test fails.
  All four mutants are caught, as the handoff says.
- Gates in the worktree: `cargo fmt --check` ok, `git diff --check` ok, `cargo clippy --locked --all-targets -D warnings` ok,
  `cargo test --locked`: 14, 60, 639 (1 ignored), 23 passed, 0 failed.
- No production code changed in round 02 (handoff); contract notes: none, so none are missing.
- Other contract points keep their round 01 evidence; round 02 changed only tests.

## Not verified

- `cargo +1.89 test` (handoff claim): not run; the default toolchain passes.
- Method note: a first set of mutants in a copy that reused the worktree's target dir all survived,
  because the test binary kept the old absolute `CARGO_BIN_EXE` path. It was a harness error, not a finding. With a clean target dir all four are killed.
