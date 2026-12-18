# Handoff: B186, round 07

## Summary

Fix round-06 D1 and D2: a peak wait marker of a preparation role (`designer`, `architect`, `contract-audit`) counts under `NextStep::Dev` while the role is still next, so the issue shows its wait time, keeps no parallel place and another issue starts. Add the holder close assertion to the round-05 D1 test.

## Changes

- `src/loop/engine.rs`: add `preparation_role_needed` for the preparation roles under `NextStep::Dev`, and use it in `peak_wait_role_needed` for `designer`, `architect` and `contract-audit`.
- `src/loop/engine/driver.rs`: make `contract_audit_is_next` `pub(super)` for `engine.rs`.
- `tests/cli.rs`: add `cruise_setup_preparation` and three CLI tests for preparation peak waits of `designer`, `architect` and `contract-audit`. Add the holder close assertion to `loop_cruise_peak_hours_after_the_peak_waits_for_a_free_place`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| D1 (lead-1): an architect preparation peak wait shows its row and takes no place | `tests/cli.rs:14789` `loop_cruise_peak_hours_architect_preparation_wait_takes_no_place`: two prepared issues, `--parallel 1`, fixed clock `2026-12-21T01:30:00Z`; the first issue needs designer then architect, architect has `peak_hours` `mon-fri 01:00-04:00`. Asserts the architect wait line (`14823`), the second issue `dev` start while the first waits (`14824`), the table row `  <first>  waits until 2026-12-21 04:00 UTC (claude)` (`14832`-`14837`), and no old role as running (`14838`). Passes. Probe (revert `peak_wait_role_needed` preparation arms to round 06): fails at `tests/cli.rs:14824:5`, with no second issue `dev` start and table rows `B1  designer, round 00, running (claude)` and `B2  waits for a free place`. |
| D1 (lead-1): designer and contract-audit preparation waits also show their row and take no place | `tests/cli.rs:14845` `loop_cruise_peak_hours_designer_preparation_wait_takes_no_place` and `tests/cli.rs:14901` `loop_cruise_peak_hours_contract_audit_preparation_wait_takes_no_place`: same fixed clock and `--parallel 1`. They assert the wait line (`14879`, `14935`), the second issue `dev` start (`14880`, `14936`), the table row `  <first>  waits until 2026-12-21 04:00 UTC (claude)` (`14888`-`14892`, `14944`-`14948`), and no role as running (`14894`, `14950`-`14953`). Pass. Probe (same round-06 revert): `cargo test --locked --quiet --test cli preparation_wait` fails at `tests/cli.rs:14888:5` and `14944:5`, where the table shows `B1  waits for a free place` instead of the wait row. |
| D2 (lead-2): the waiting issue starts after the holder closes | `tests/cli.rs:14647` asserts `Step: closer <holder>, agent claude, round 01, closed` is before `Step: lead <waiting>, agent claude, round 01, started` (`holder_closed_at < lead_at`) in `loop_cruise_peak_hours_after_the_peak_waits_for_a_free_place`; the test passes. Probe in a copy with `issue_waiting_peak` using `!peak_wait_active(...).is_empty()` (round-05 behavior): fails at `tests/cli.rs:14647:5` with `Step: lead B1 ... started`, `accepted`, `Step: closer B1 ... started`, `closed` before `Step: dev B2 ... handoff written`. |
| Gates and earlier contract items | The full test suite passes and the earlier evidence in rounds 01 to 06 still applies. `cargo test --locked --quiet --test cli peak_hours` passes, 21 tests. |

## Contract notes

None.

## Checks run

In `/config/workspace/Billet-b186`, default `TMPDIR`:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --all-targets -- -D warnings`: pass.
- `cargo test --locked --quiet --test cli peak_hours`: pass, 21 tests.
- `cargo test --locked --quiet`: pass on a quiet host (load 5.87): 14, 0, 68, 761 (760 passed, 1 ignored), 23, 0, 0. Earlier runs under host load 122 to 171 failed timing tests; `peak_hours` passed alone, and `RUST_TEST_THREADS=4 cargo test --locked --quiet` passed under load 125.67.
- `cargo +1.89 test --locked --quiet`: pass on a quiet host: 14, 0, 68, 761 (760 passed, 1 ignored), 23, 0, 0. `RUST_TEST_THREADS=4 cargo +1.89 test --locked --quiet` also passed under load 33.57.
- Probes ran in a copy under `/config/workspace/Billet/tmp/`; the copy and scratch files were deleted after the probes.
- `blt-loop fingerprint` warned that untracked `src/loop/peak.rs` is a work file; it stays in the change.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b186
Branch: b186-let-a-cruise-agent-wait-out-its-peak-hours
Fingerprint: HEAD 59357a9e4261248d96deb0eb3673b006910871fa diff 1d3164c54c19 untracked 441e26ddc6de
Change: 086f46a15ea6e00af47299509693aa84fa31c49a
Change base: 59357a9e4261248d96deb0eb3673b006910871fa
Change tree: 8f2b458bb8c798bad5da19532e965fdc34fa10f5
