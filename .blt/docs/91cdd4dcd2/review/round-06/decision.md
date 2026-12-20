# Decision: B226, round 06

## Verdict

accepted

## Changes

### D1

- Change: Keep a replacement start under one cruise end lock through precheck, old-end read, output, publish and cleanup. Remove the staged `stop-shown.loop-old` aside before releasing the lock. Signal only after publish and cleanup.
- Where: `src/loop/cruise.rs:1641-1739`, `src/loop/engine.rs:1366-1380`.
- Proof: `loop_cruise_replacement_prints_each_old_end_once`, `loop_cruise_replacement_output_failure_keeps_the_old_end`, `loop_cruise_failed_new_start_keeps_old_run_and_events` and `loop_cruise_restart_collects_new_stops_in_one_signal` passed. The tests assert old-end output order, failure rollback, queue and run state, signals and no leftover aside.

### D2

- Change: Read the run ID before checking for an ended run and pass that ID to the ended-run reader. A reader whose run disappeared prints `Next: none` without taking a replacement run.
- Where: `src/loop/cruise.rs:1398-1402, 475-487`.
- Proof: `loop_cruise_no_id_reader_keeps_the_end_it_saw` passed. Its old reader left the replacement end and emitted no signal.

### D3

- Change: Read queue, settings, `default.table` and old-format `roles` in one `engine::in_run` view. Recheck that the same run is live before a refusal and retry if the run changed before the final write.
- Where: `src/loop/cruise.rs:803-821, 873-895, 1100-1104`.
- Proof: `loop_cruise_waiting_add_replans_with_the_replacement_default` and `loop_cruise_waiting_add_lists_profiles_of_the_replacement_run` passed. Both replacement directions use the replacement run's data and refuse without writing when no default is available.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-4 | Proposal only and outside D1-D3. The round 05 decision keeps it outside B226. |

## Decided by the person

No new contract text or scope decision. The existing D1-D3 contract points remain unchanged.

## Sources

- `blt show B226`
- `.blt/docs/91cdd4dcd2/architecture.md`
- `.blt/docs/91cdd4dcd2/contract-audit.md`
- `.blt/docs/91cdd4dcd2/feedback-6.md`
- Round 05 audit and decision
- Round 06 handoff and targeted test output
