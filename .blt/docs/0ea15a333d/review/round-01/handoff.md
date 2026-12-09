# Handoff: B144, round 01

## Summary

Updated the receive author-date tests in `tests/cli.rs` to compare timestamps as seconds since Unix epoch instead of strings, added a long-path test (`> 100` bytes for both `TMPDIR` and `XDG_STATE_HOME`), and updated `receive_check_registry` in `loop/bin/loop` to print the full cleaned `blt check` findings instead of cutting at 240 characters.

## Changes

- `loop/bin/loop:4818-4856`: in `receive_check_registry`, clean control bytes from `blt check` stdout (`$RECEIVE_TMP/bltout`), drop a leading `Registry: ` line, indent each line by two spaces, and print the full findings via `refuse` when non-empty; otherwise print cleaned `blt check` stderr (`$RECEIVE_TMP/err`) in full, or stop with `"blt check fails on the final candidate."`.
- `tests/cli.rs:30034-30112`: added `days_from_civil`, `iso_unix_seconds`, and unit test `iso_unix_seconds_compares_utc_formats_as_times`.
- `tests/cli.rs:30126-30167`: in `receive_reuses_accepted_renumber_candidate`, compared `author_time` (via `iso_unix_seconds`) against `accepted_time` for both `candidate` and `rebased`.
- `tests/cli.rs:30613-30675`: added `loop_receive_blt_check_prints_full_findings_under_long_temp_path`, running `receive` with `TMPDIR` and `XDG_STATE_HOME` longer than 100 characters on a branch with three missing blockers (`1dead0`, `2dead0`, `3dead0`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Compare receive test dates as times, not as text | `tests/cli.rs:30034-30112` (`iso_unix_seconds`, `iso_unix_seconds_compares_utc_formats_as_times`) and `tests/cli.rs:30127,30139-30142,30167`; `cargo test -q --locked --lib --test cli` passed (13 lib, 349 cli) |
| Print `blt check` findings in full on `receive` failure, unaffected by registry path length | `loop/bin/loop:4827-4855` (`receive_check_registry` prints full `cr_findings` or `cr_err` without `receive_safe_line` / `cut -c1-240`); `tests/cli.rs:30595-30610,30615-30675` (`loop_receive_no_audit_keeps_merge_gates` and `loop_receive_blt_check_prints_full_findings_under_long_temp_path` assert `missing issue 1dead0`, `2dead0`, `3dead0`) |
| Three tests pass with git printing `Z` | Probe wrapper `/usr/bin/git` replacing `+00:00` with `Z` on `show` with `%aI` in `PATH`: `cargo test -q --locked --test cli -- loop_receive_reuses_accepted_renumber_candidate loop_receive_reuses_rebased_renumber_candidate loop_receive_no_audit_keeps_merge_gates loop_receive_blt_check_prints_full_findings_under_long_temp_path` passed (4 passed, 0 failed) |
| Three tests pass with a temp path longer than 100 characters | `tests/cli.rs:30615-30675` asserts `long_tmp.as_os_str().len() > 100` and `long_state.as_os_str().len() > 100`; passed in `cargo test -q --locked --lib --test cli` and `cargo +1.89 test -q --locked` |
| CI on main is green on all three systems | not verified (runs on GitHub CI after merge to `main`) |
| Gates from the README pass | `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test -q --locked --lib --test cli`, `cargo +1.89 test -q --locked`, and `cargo run -q --locked -- check` all exited 0 |

## Contract notes

none

## Checks run

- `sh -n loop/bin/loop` -> exit 0
- `cargo fmt --all -- --check` -> exit 0
- `cargo clippy --locked --all-targets -- -D warnings` -> exit 0
- `cargo run -q --locked -- check` -> exit 0 (`registry is clean`)
- `cargo test -q --locked --lib --test cli` -> exit 0 (13 lib passed, 349 cli passed, 0 failed, 0 ignored)
- `cargo +1.89 test -q --locked` -> exit 0 (13 lib passed, 0 doc passed, 349 cli passed, 0 failed, 0 ignored)
- `Z`-date git probe (`PATH=".../probe-b144-zgit:$PATH" cargo test -q --locked --test cli -- loop_receive_reuses_accepted_renumber_candidate loop_receive_reuses_rebased_renumber_candidate loop_receive_no_audit_keeps_merge_gates loop_receive_blt_check_prints_full_findings_under_long_temp_path`) -> exit 0 (4 passed, 0 failed)

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b144
Branch: b144-make-the-receive-tests-pass-on-every-ci-runner
Fingerprint: HEAD 3d9e85d5af1eb6436c5a64d9445b62fc40edd886 diff f37ece7f51c2 untracked e69de29bb2d1
