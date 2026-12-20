# Audit: B226, round 06

## Verdict

accepted

## Code state

Matches the handoff: HEAD `37317ee2f9d2db971b4952f57056a8f1b8bcf3c4`, diff `8963d1e1d9df`, untracked `e69de29bb2d1`. The worktree stayed unchanged during this audit.

## Reports used

No other round 06 auditor report was present. I used the round 06 handoff, the round 05 lead audit and decision, `feedback-6.md`, the architecture, the contract audit and the issue contract.

## Findings

None.

## Advice

- D1 is complete. Accept the single end-lock replacement path and its failure behavior.
- D2 is complete. Accept binding a no-ID reader to the run ID read before the end check.
- D3 is complete. Accept reading queue, settings, `default.table` and old-format `roles` in one run view, with retry on a changed run.
- No contract text needs changing. `lead-4` remains outside this issue as recorded in round 05.

## Verified claims

- D1 was checked by running `loop_cruise_replacement_prints_each_old_end_once`, `loop_cruise_replacement_output_failure_keeps_the_old_end`, `loop_cruise_failed_new_start_keeps_old_run_and_events` and `loop_cruise_restart_collects_new_stops_in_one_signal`. The tests cover the end lock through output and cleanup, a failed output, a failed publish and removal of `stop-shown.loop-old`. The source keeps the end guard until cleanup and signals only after publish and cleanup.
- D2 was checked by running `loop_cruise_no_id_reader_keeps_the_end_it_saw`. `attempt` reads `run-id` before the end-check gate and passes that ID to `ended_run_read`. The old reader prints only `Next: none` and leaves the replacement end.
- D3 was checked by running `loop_cruise_waiting_add_replans_with_the_replacement_default` and `loop_cruise_waiting_add_lists_profiles_of_the_replacement_run`. `running_run` reads queue, settings, `default.table` and `roles` inside one `in_run` call, and the final write uses the same run ID. A changed run retries before writing. Both default directions were checked.
- The six round 06 tests named in the handoff passed, with 6 passed and 0 failed.
- README gates were checked by probe. `cargo fmt --all -- --check`, `git diff --check`, native clippy with `-D warnings`, Windows-target clippy with `-D warnings`, and the full locked offline test suite passed. The full suite reported 874 passed, 1 ignored, then 23 passed in the second test target.
- Files were checked by probe. `git status --short` showed the handoff files only, and the required source and test files were readable. The tests exercise missing and staged state files. No empty or unreadable handoff file was observed.
- A tool or command failing in the middle was checked by probe. The `/dev/full` output test leaves all old run files and the new issue state unchanged. The staged publish failure test leaves the old settings, queue and events intact.
- Parallel work was checked by probe. Replacement starts, readers, stops and the waiting add tests overlap processes and assert run IDs and queue contents. Other loops or issues changing `main` were not used because this audit runs against the fixed linked worktree.
- Submodules, nested checkouts, renames and long histories were not used here because the changed paths operate on the cruise state directory and do not traverse repository history or source trees.
- Another OS and another Git version were not used here. Windows-target clippy passed, but live Windows execution, case-insensitive filesystems, long paths and other Git versions were outside the available probe environment.
- A run started again or stopped in the middle was checked by probe. The restart-stop test and the failed replacement tests cover stop, replacement, retry and cleanup. Kill-and-restart behavior from earlier accepted rounds remained covered by the full suite.

## Mutants

- D1 mutant proof was checked from the handoff and the targeted test assertions. Removing the explicit `stop-shown.loop-old` cleanup fails the restart-stop test. Moving old-end output after publish fails the output-failure and replacement-order tests.
- D2 mutant proof was checked from the handoff and the targeted assertion. Reading `run-id` after the end-check gate makes the old-reader test observe the replacement signal and fail.
- D3 mutant proof was checked from the handoff and the targeted assertions. Reading saved defaults outside the run view or removing `run_still_live` makes the replacement-default or no-default test fail.
- Text, documentation and configuration points have no product mutant.

## Not verified

- Live execution on Windows, another Git version, a case-insensitive filesystem and long paths. The source does not add path traversal or platform-specific code in D1-D3, and Windows clippy passed.
- The previously rejected `lead-4` answer/driver proposal. It is outside D1-D3 and remains rejected by the round 05 decision.
