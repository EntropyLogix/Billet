# Decision: B129, round 04

## Verdict

changes needed

## Changes

Stage 1 is not accepted yet. By Q3 this is a fix round of stage 1: round 05 fixes D1 only and adds no new stage. D1-D4 of round 03 are done (see `audit-lead.md` of this round). Reports used: `audit-lead.md` of this round (the only report).

### D1 (P1) No random `Text file busy` in the golden harness (lead-1)

- Change: a test that runs a copy of the Rust binary (`set_up_mode` with an entry) never fails with `Text file busy` because other tests start processes at the same time.
- Where: `tests/loop_golden.rs:354` (`fs::copy(exe, entry)`), used by `rust_renamed_command_prints_real_path_when_called_through_link`, `rust_version_warning_quotes_reinstall_commands`, `rust_flow_uses_embedded_readme_and_builtin_version`.
- Done when: in the worktree, 40 runs of `cargo test --locked --quiet --test loop_golden` all pass (the handoff gives the command and the count); the tests of D1 and D2 of round 03 still catch M1, M2, M3, M4, M12 and M13 (invoked path).

All rounds end with the README gates (`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo +1.89 test --locked`) and `cargo check --target x86_64-pc-windows-msvc --bin blt-loop --test loop_golden`. Nothing is installed from the branch (A10).

## Rejected points

| Point | Reason |
| --- | --- |
| M13 of round 03 (no `canonicalize`) survives on Linux | Linux `current_exe` already gives the real path, so the mutant changes no behavior there; the invoked-path mutant fails the test. macOS is left to CI. |
| `version_warning_records_and_replays` fails in a copy with no tag `v1.5.0` | The recorder needs the tag by design (G2); it passes in the worktree. |
| Contract notes B105, B138, B115, B147 not done | Planned for stages 2, 3 and 13 in `## Steps`; the handoff names the stage of each. |

## Decided by the person

No contract or scope point in this round.

## Sources

- `.blt/docs/50887669ec/review/round-04/audit-lead.md`, `handoff.md`; `.blt/docs/50887669ec/review/round-03/decision.md`; `blt show B129`; gates, repeated runs, probes and mutants listed in the audit report.
