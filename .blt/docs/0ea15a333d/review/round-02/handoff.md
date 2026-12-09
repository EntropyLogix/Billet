# Handoff: B144, round 02

## Summary

`receive` shows both findings and warnings when `blt check` fails. The long-path test checks each full problem and hint, and the memory size warning.

## Changes

- `loop/bin/loop:4827-4843` cleans both output streams, drops the leading `Registry:` line from stdout, and prints both streams without a length cut. It keeps the refusal, verdict, and next step.
- `tests/cli.rs:30615-30698` puts a valid `memory.md` over 2048 bytes on the test base and checks all three missing blockers and their hints. The date checks from round 01 are unchanged.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Compare dates as times | `tests/cli.rs:30104-30111` checks `Z`, numeric offsets, and a different time. `tests/cli.rs:30125-30142,30167` compares Unix seconds for the accepted and rebased commits. Both receive tests passed. |
| Print full findings on a long path; D1 | `tests/cli.rs:30634-30635,30675-30683` checks both paths are over 100 bytes and checks full lines for `1dead0`, `2dead0`, and `3dead0`. In a separate copy, dropping each hint on its own made the test fail at `tests/cli.rs:30682`. |
| Keep findings and warnings; D2 | With the large base memory at `tests/cli.rs:30618-30625`, the same test checks exit 2, `Verdict:`, `Next:`, the full warning, no `Registry:` line, no merge, and no push (`tests/cli.rs:30665-30697`). Dropping stderr made it fail at `tests/cli.rs:30684`. The control byte filter is at `loop/bin/loop:4830-4831`. |
| Run the three named tests with `Z` and long paths | In a separate copy, all three tests and the long-path test passed with wrappers on `PATH`. The Git wrapper changed three `%aI` dates from `+00:00` to `Z`. The `mktemp` wrapper made 11 receive worktree paths of 213 to 342 bytes. |
| CI on `main` is green on all three systems | Not verified. Check CI after the change reaches `main`. |
| Pass the README gates | Format, Clippy, and the full suite on stable and Rust 1.89 passed. See Checks run. |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`: passed.
- `cargo test -q --locked --test cli -- loop_receive_blt_check_prints_full_findings_under_long_temp_path loop_receive_no_audit_keeps_merge_gates loop_receive_reuses_accepted_renumber_candidate loop_receive_reuses_rebased_renumber_candidate iso_unix_seconds_compares_utc_formats_as_times`: 5 passed.
- `cargo fmt --all -- --check` and `cargo clippy -q --locked --all-targets -- -D warnings`: passed.
- `cargo test -q --locked` and `cargo +1.89 test -q --locked`: 13 library tests and 349 CLI tests passed on each.
- `cargo run -q --locked -- check`: registry is clean. `git diff --check`: passed.
- In a separate copy, `cargo test -q --locked --test cli -- loop_receive_blt_check_prints_full_findings_under_long_temp_path --exact`: passed with the final script and failed for each of the four changes that dropped output. The copy was removed. `git status --short` showed only the two intended code files changed in the issue worktree.

## Disputed

None.

## Unrelated problems recorded

B145: `receive_check_registry` loses exit 124 after a failed `if` with no `else`. A `sh -c` check of that form returned 0. No change to time limit handling in B144.

Worktree: /config/workspace/Billet-b144
Branch: b144-make-the-receive-tests-pass-on-every-ci-runner
Fingerprint: HEAD 3d9e85d5af1eb6436c5a64d9445b62fc40edd886 diff ad83e82b38a7 untracked e69de29bb2d1
Change: ceaa9b1abf3d5a2c033574861ab84f362b85c656
