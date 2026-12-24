# Lead audit: B301, round 02

## Verdict

changes needed

## Findings

### lead-1 (P1)

- Kind: forced failure
- Place: `src/loop/navigate/transcripts.rs:255-263` (`mark_start`), called by `src/loop/navigate.rs:2337-2341`
- The all-or-nothing registration does not include the `started` file. `mark_start` ignores a write error after `register_start` has already added the session to `sessions` and written `root`. The command then exits as if the session joined.
- Reproduce in a temporary project. Register `claude:s1`, replace its `started` file with a directory, then run `navigate` as `claude:s2`. The output has no failure line, `sessions` gains `claude:s2`, and `started` stays a directory.
- Expected: a failed `started` write leaves `root`, `sessions` and `started` at their previous bytes, reports the one-line registration failure first, and does not continue as if the session joined.

## Verified claims

### D7 legacy ownership

- Missing `root` with a `sessions` row, missing `root` with only a `started` row, and no transcript `cwd` are covered by `tests/cli.rs:60170` (`loop_navigator_old_registration_without_root_keeps_its_project`). The test passes.
- A linked worktree, a removed project, and the foreign-project load path are covered by `tests/cli.rs:60035` (`loop_navigator_session_stays_the_navigator_of_its_first_project`). The test passes.
- A mutant that skips `project_by_transcript` makes `loop_navigator_old_registration_without_root_keeps_its_project` fail. The regression test catches the old bug.

### D8 registration writes

- A failed `root` write, no new talk file, no new registration rows, and load continuing are covered by `tests/cli.rs:60240` (`loop_navigator_registration_changes_nothing_when_a_write_fails`). The test passes.
- A failed `sessions` write with a new root and with an old root is covered by `src/loop/navigate/load.rs:563-585`. Both unit tests pass. A mutant that removes the rollback makes both tests fail.
- A failed `started` write is not handled. The forced-failure probe above reproduces `sessions` changing after `started` fails. This is lead-1.

### Earlier points D1-D6

- The focused navigator run (`cargo test -q --locked --test cli loop_navigator_`) passed 152 tests. It covers list read-only registration, one-project ownership, read-line placement, long-output warning, hook day selection, and image parts.
- The full gates pass: `cargo fmt --check`, native clippy with `-D warnings`, Windows-target clippy with `-D warnings`, and `cargo test -q --locked --no-fail-fast` (1079 CLI, 185 binary, 14 and 23 other tests, one ignored).
- No mutant was made for D1-D6 because this is a later round and those points have no new or changed test in this handoff. Their existing focused tests and the full suite pass.

### Other cases

- Files, parallel projects, linked checkouts, removed projects, and rerun behavior were checked by the named D7/D8 tests and the full suite. Separate first-round probes are not used in this later-round audit.
- The handoff fingerprint matches the worktree. No code change was made during this audit.

## Contract and scope advice

- D1: keep `load --list` free of registration changes. Done.
- D2: keep one live project owner per session, including linked worktrees and a removed project. Done.
- D3: keep the read line before notes and once at the end. Done.
- D4: keep the long-output first-line warning. Done.
- D5: keep the 59 KB and 60 KB hook boundary and no hook writes. Done.
- D6: keep image blocks as separate `[image]` parts. Done.
- D7: keep legacy ownership from transcript `cwd` and the unknown-owner line. Done.
- D8: extend all-or-nothing registration to `started`; this is the only change needed.

## Reports used

- `.blt/docs/0297f2a367/review/round-02/handoff.md`
- `.blt/docs/0297f2a367/review/round-01/decision.md`
- No other round-02 auditor report was in progress.
