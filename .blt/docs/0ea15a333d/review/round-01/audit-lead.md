# Audit: B144, round 01 (lead)

## Verdict

changes needed

## Code state

The worktree matches the handoff: HEAD `4038f26e19cf3afe730f6f8468eb0d761a14effe`, diff `f37ece7f51c2`, untracked `e69de29bb2d1`. The diff changes only `loop/bin/loop` and `tests/cli.rs`.

## Findings

### lead-1 (P2) The tests miss lost hints

- Where: `tests/cli.rs:30665-30667`, `tests/cli.rs:30600`; output from `src/commands.rs:2050-2055`.
- Problem: The tests check for the missing issue IDs but not the hints. Each finding from `blt check` has a problem line and a hint line. The tests pass when `receive` drops every hint.
- Reproduce: In a copy, add `| map(select(startswith("  hint: ") | not))` after `| rstrip` in the `cr_findings` filter. Run `cargo test -q --locked --test cli -- loop_receive_blt_check_prints_full_findings_under_long_temp_path loop_receive_no_audit_keeps_merge_gates`. Both tests pass.
- Expected: The long-path test checks the full problem and hint for each missing blocker. It fails when any hint goes missing.

### lead-2 (P3) The refusal loses standard error when there are findings

- Where: `loop/bin/loop:4836-4844`; warning from `src/commands.rs:2060-2074` and `src/main.rs:21-22`.
- Problem: `receive` stops after it prints standard output. It no longer shows the warning from standard error if `blt check` also reports a problem.
- Reproduce: In a new Git checkout with a path over 100 characters, set a valid `memory.md` over 2048 bytes in the base and add an issue with missing blocker `1dead0`. Run `receive_check_registry` on that tree with the real `blt` and both guards active. `blt check` prints the problem and hint on standard output and the memory size warning on standard error. The code at the branch base shows the warning. The current code exits 2 and shows the problem and hint, but not the warning.
- Expected: On refusal, show the findings and the warning, then the same `Verdict:` and `Next:` lines.

## Verified claims

- The changed date checks compare Unix seconds for both the candidate and the rebased candidate (`tests/cli.rs:30127,30139-30142,30167`). The parser test also checks zero and nonzero offsets (`tests/cli.rs:30102-30112`). No product mutant: only the test reads and compares these dates, and a probe checked the format change.
- The three named receive tests passed with a Git wrapper that changed three `%aI` dates to `Z` and an `mktemp` wrapper that made all candidate worktree parent paths over 100 characters. A separate run with the Git wrapper also passed the new test, which sets and checks both long paths (`tests/cli.rs:30619-30644`).
- The real `blt check` probe showed that `receive` drops the long `Registry:` line and keeps the problem and hint. A probe with standard error only kept a line over 300 characters and a second line, replaced the escape byte, and used the generic refusal when there was no text. The mixed output loses the warning (`lead-2`). The mutant that drops hints survived both check tests (`lead-1`).
- `sh -n loop/bin/loop`, `cargo fmt --all -- --check`, `cargo clippy -q --locked --all-targets -- -D warnings`, and `cargo run -q --locked -- check` passed. `cargo test -q --locked --lib --test cli` and `cargo +1.89 test -q --locked` both passed with 13 lib and 349 CLI tests.
- The role listed no `Contract notes:` IDs. The handoff lists none.

## Not verified

- CI on `main` on Linux, macOS and Windows. Check the CI run for the integrated change. The local format and path probes are not a CI run.
