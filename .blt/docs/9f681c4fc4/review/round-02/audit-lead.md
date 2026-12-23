# Audit: B278, round 02 (lead)

## Verdict

accepted

## Code state

Code matches the handoff (HEAD e5f6f50, diff 5f4f8e448c68). Only `tests/cli.rs` changed; `src/` has no diff.

## Findings

None.

## Verified claims

- D1 (strict stops back): I read the diff. The helper `cruise_stop_or_ended` (`tests/cli.rs:14398`) now needs exit 2, empty stdout, `no cruise run is running.`, then `cruise/end` or no `cruise/settings`. Five calls remain, in three tests (16928, 68287, 68359, 76323, 76371). At each I read the flow: the run ends by itself (no gate, sleep or waiting session). Other stops: 6 changed lines with the stop text in the diff, all in the helper form. Strict stops are `s.ok` as in the base (118 in base, 114 now, 4 calls moved to the helper).
- Mutant `|| ids.is_empty()` at `src/loop/cruise.rs:2615`, in a copy with a clean target dir (first try ran the original binary, because the copied test binary had the old path; I discarded that run): the strict close-wait test failed with `no cruise run is running.`; test 2, the other four helper tests and test 4 and test 1 passed. Checked by a mutant.
- D2: the diff has no change at the two stop-ID tests. Checked by the diff.
- Test 1: waits for printed `Stop:` lines under the same deadline (`tests/cli.rs:22975-22981`); passes. Test 3: full `Step: closer` line (16825-16841); passes. Test 4: `engine_start_saved` needs `started=1` last (63970-63976); passes with its three callers' tests in the handoff run. Ran the six tests: 6 passed.
- `cargo fmt --check`: pass. `git status`: only `M tests/cli.rs`.
- Round 01 items: D1 and D2 are done (above). Cases of the group (stop with no run to stop): all 5 helper places checked; strict places stay strict.
- First-round cases (files, parallel, system, restart): not used here, because it is a later round and the change is test code only.

## Not verified

- Full test suite, clippy and the 32-run load test: taken from the handoff; not run again.
