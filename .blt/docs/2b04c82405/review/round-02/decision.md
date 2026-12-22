# Decision: B273, round 02

## Verdict

accepted

## Changes

None. Round-01 D1 is done: the test `loop_navigator_shared_refuses_files_file_and_link_and_place_refuses_files_folder` in `tests/cli.rs` covers the regular file, the symlink and `place DIR`; mutants M1, M2 and M3 each fail it (`audit-lead.md`, Verified claims).

## Rejected points

| Point | Reason |
| --- | --- |
| `cargo test --locked` failed once in each of two runs, in `loop_cruise_peak_hours_close_wait_names_the_next_free_agent` and `loop_cruise_peak_hours_starts_a_waiting_auditor_while_another_runs` | Timing tests under a load of about 40 on 22 cores; each passes alone. The B273 code acts only with shared notes (`src/loop/navigate.rs:816`, `:961`), which these tests do not set up. Not from this change. |

## Decided by the person

No contract point needs a decision; the contract is not changed.

## Sources

- `.blt/docs/2b04c82405/review/round-02/audit-lead.md`. No other auditor reports.
