# Audit: B122, round 01 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `43ce80faebe8cf6eb0fe395992a7f515b0aff1e0`,
diff `8567f534521f`, untracked `e69de29bb2d1`. Only `loop/bin/loop`
changed.

## Findings

### lead-1 (P2) The Windows job does not run either report test

- Where: `tests/cli.rs:22967-22969,23072-23074` and `.github/workflows/ci.yml:16-26`.
- Problem: The contract at the start of the round asked for both tests
  to pass on `windows-latest`, but `#[cfg(unix)]` leaves both tests out
  of the Windows test binary.
- Reproduce: `rustc --print cfg --target x86_64-pc-windows-msvc` shows
  `target_family="windows"` and no `unix`. The `windows-latest` test log
  in CI run `47830924972` shows 74 CLI tests and does not list either
  report test.
- Expected: Both tests run and pass on all three named runners, unless
  the person changes the Windows requirement.

## Verified claims

- CI run `47830924972` failed both report tests on `ubuntu-latest`.
  The same tests passed on `macos-latest`; its separate `receive` failure
  is in B128. The `windows-latest` test step passed without the two tests.
- I fed the token rows from both fixtures into `report_table` from the
  base and from the worktree. The base gave the false `+` marks with
  GNU Awk 5.2.1. For the first fixture, a trace after the old addition
  showed small positive values in the unknown Input counter, with no
  missing Input cells. The fix gave `210.6k 40.4k 4.4M 141.5k+` for
  the first fixture, as did the base with mawk. The fix gave
  `1.4k 162 1.3k 44+` for the second fixture with GNU Awk.
- `cargo test --locked --quiet --test cli loop_report` with GNU Awk
  5.2.1 passed all 17 tests. The assertions at `tests/cli.rs:22983`
  and `tests/cli.rs:23133` check the full width and totals, and both
  keep `+` for missing Cache write data. The missing transcript test
  at `tests/cli.rs:23009-23019` checks `+` in all four totals.
- A separate probe with GNU Awk and mawk gave `0 17+ n/a 41` in
  `Total`: known zero, mixed known and empty, all missing, and all
  known. It also checked the two sessions in one role row and the
  supervisor row. No mutant: no test changed, and direct probes
  covered the changed counts.
- `cargo fmt --check`, `cargo clippy --locked --quiet --all-targets
  -- -D warnings`, `cargo test --locked --quiet`, `cargo +1.89 test
  --locked --quiet`, and `git diff --check` passed. Each full Linux
  test run passed 333 tests.
- The handoff has `Contract notes: None`. No contract notes were listed
  for the round.

## Not verified

- No GitHub CI run has tested the fix in the handoff. A run of the
  same code on the named runners would give that evidence. Local GNU
  Awk tests do not prove a pass on `macos-latest` or `ubuntu-latest`.
