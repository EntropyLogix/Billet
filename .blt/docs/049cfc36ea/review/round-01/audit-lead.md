# Audit: B304, round 01 (lead)

## Verdict

accepted

## Code state

`blt-loop audit B304` printed `Code: matches the handoff` with HEAD `6b570c103cb87b93c91f7a21455ceb4f3cf9318c`, diff `5fef081dbf15`, and untracked `e69de29bb2d1`.

## Findings

None.

## Verified claims

- Mac cause and fix: checked by a probe. The local Mac diagnostic log `tmp/remote/billet-mac-20261224-201010.log` records the old failure at `tests/cli.rs:89302`, the dev call before replacement, and the later version, no-version, and missing-program checks. The local Mac 5-run log `tmp/remote/billet-mac-20261224-201615.log` ends with `114 passed; 0 failed`.
- The launch gate is test-only: checked by code read at `src/loop/engine/driver.rs:752` and `src/loop/engine.rs:1840`. `pause_at_gate` returns when the environment variable is absent. The changed engine path still calls `program_changed` immediately after the gate.
- Changed-program behavior: checked by a probe. `cargo test --locked --quiet --test cli loop_engine_` passed with `114 passed; 0 failed`. The missing, no-version, and other-version tests retain the `assert!(!s.root.join("cruise-calls").exists())` assertion and stop-state assertions.
- Same-version behavior: checked by a probe. The same-version tests passed in the named Linux run and the Mac 5-run log. A mutant replacing the `program_changed` result with `true` made `loop_engine_work_starts_next_role_after_install_of_same_version` fail after 120 seconds.
- Missing and unreadable files: checked by a probe. The engine missing-program test passed locally and in the Mac log. The Windows test writes invalid UTF-8 to the old day file and preserves it. The Windows log `tmp/remote/billet-win-20261224-202610.log` shows all 40 talk tests passed.
- Windows path construction: checked by a probe. The previous Windows log `tmp/remote/billet-win-20261224-202653.log` shows the slash mismatch at `src\\loop\\navigate\\talk.rs:3493`; the new Windows log shows the same test passing. The helper now uses `dir.join("talks").join(...)`.
- Assertions and scope: checked by code read of the diff. No assertion was removed or weakened. The changed files are limited to `src/loop/engine/driver.rs`, `src/loop/navigate/talk.rs`, and `tests/cli.rs`. The handoff has no `Contract notes:` IDs.
- Mutant for changed or missing program checks: checked by a probe in a temporary copy. Replacing the pre-launch `program_changed` condition with `false` made `loop_engine_stops_when_program_is_missing` fail at the stop-reason assertion.
- Mutant for same-version continuation: checked by a probe in a temporary copy. Forcing the condition true made the same-version role-start test fail.
- `cargo fmt --all -- --check`: checked by a probe, exit 0.
- `cargo clippy --locked --all-targets --quiet -- -D warnings`: checked by a probe, exit 0.
- `cargo test --locked --quiet`: checked by a probe, exit 0. Results were 14, 197, 1122, and 23 passed tests, with 1 ignored test.
- Files missing, unreadable, not made by the tool, or empty: checked by probes in the B304 tests. Missing installed programs, invalid old files, and empty marker state are exercised. No new file-copy path was added.
- A command failing in the middle of a change and all-or-nothing state: checked by the changed-program tests. A failed pre-launch check writes a failed stop, makes no agent call, and does not write an end state. The assertions passed on Linux and Mac.
- Parallel work: not used here, because B304 changes the single-driver pre-launch synchronization and a path expression. The full suite, including existing parallel engine tests, passed.
- Submodules, nested checkouts, renames, and long histories: checked by a probe with `git status`, `git diff --name-status`, and the changed-program rename helper. No repository structure changed. Long-history traversal is not used by this change.
- Another OS, Git version, and case-insensitive filesystems: checked by probes on local Linux plus the recorded Mac and Windows runs. The Windows path mismatch and its fix are directly shown in the two local Windows logs. Git behavior is not changed by B304.
- A run started again or stopped in the middle: checked by the engine tests with `start_again`, stop-state assertions, and the full suite. All passed.
- Windows path mutant: not used here, because Linux `Path` uses `/` and cannot execute the Windows separator case. The recorded Windows run is the direct probe for this platform-specific contract point.

## Not verified

None.

## Scope advice

- Keep the launch gate, the unchanged stop assertion, and the `Path::join` helper. No contract or scope change is advised.
- No package gate is needed because the handoff has no packaging change.

## Reports used

The lead report is the only report in progress or finished for this round. No other auditor report was present.
