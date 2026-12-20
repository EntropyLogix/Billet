# Handoff: B234, round 01

## Summary

Added optional `supervisor.projects` (`{"ROOT": "NAME"}`) to the loop file. One shared lookup in `src/loop/session.rs` picks the default profile in this order: `--profile NAME`, then the entry of the project, then `supervisor.default`. It runs in `work`, `session one`, `navigate cruise` and `receive`, and works the same in a linked worktree as in the main checkout. `blt-loop config --show` and the `work` and cruise headers say that the default comes from the project entry. Validation reports `supervisor.projects` problems with path `supervisor.projects.ROOT` and allows entries for directories that do not exist. `loop/roles/config.md` and `loop/README.md` describe the key.

## Changes

- `src/loop/session.rs`: added `project_profile`, matching `ROOT` with `path_bytes` and `String::from_utf8_lossy` as in `navigator`. Updated `default_in_supervisor` and `default_profile` to take `root: &Path`, check `project_profile` first, and return reason `"project entry"`. Updated both calls in `choose_roles` to pass `&run.issue.root`.
- `src/loop/cruise.rs`: passed `root` to `session::default_in_supervisor`.
- `src/loop/receive/audit.rs`: replaced the inline `supervisor.default` lookup with `crate::session::default_in_supervisor(sup, &self.main, agent)`.
- `src/loop/config.rs`: allowed `"projects"` in `supervisor`; validated that it is a JSON object and each value is a non-empty text naming a profile in `supervisor.profiles`, with path `supervisor.projects.ROOT` (no directory existence check); updated `profile_rows` to call `session::project_profile(supervisor, root)` and mark the project's default profile as `(default for this project, from project entry)` or append `, and for this project from project entry` when it is also in `supervisor.default`. Added unit test `supervisor_projects_checks_object_text_and_profile`.
- `loop/roles/config.md`: documented `projects`, updated `invoke` and `default` wording, and told the configurator to keep `supervisor.projects` when writing the file.
- `loop/README.md`: documented `supervisor.projects` under Supervisor and updated the Navigator cruise default-profile sentence.
- `tests/snapshots/loop/config/forms/expected.json`: updated to match `loop/roles/config.md`.
- `tests/cli.rs`: added `loop_supervisor_projects_applies_to_work_session_one_cruise_and_config` and `loop_receive_uses_project_entry_profile_and_default_for_other_project`.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| 1. Optional `supervisor.projects` key, `ROOT` matched like `navigator` | `src/loop/session.rs` `project_profile`; `src/loop/config.rs:1663`; `tests/cli.rs:73006` (passes with canonical main root and without `projects`) |
| 2. Order `--profile`, then project entry, then `supervisor.default`, for every agent | `tests/cli.rs:73006` (`work`, `session one`, `navigate cruise` with `CLAUDECODE=1`, unknown agent `[]`, and `--profile one`); `tests/cli.rs:73332` (`receive` with `CLAUDECODE=1` and without `CLAUDECODE`) |
| 3. Shared function for `work`, `session one`, `navigate cruise`, `receive`; same in linked worktree | `src/loop/session.rs` `default_in_supervisor` used by `choose_roles` (`work`, `session one`, `navigate cruise`), `src/loop/cruise.rs:1556`, and `src/loop/receive/audit.rs:509`; linked worktree checked in `tests/cli.rs:73006` for `config --show`, `work`, `session one`, and `navigate cruise`; other project still gets `supervisor.default` in both tests |
| 4. `config --show`, `work`, and cruise header say project entry | `tests/cli.rs:73006`: `config --show` prints `Profile two (default for this project, from project entry), rounds: 3` (and `Profile one (default for claude, and for this project from project entry), rounds: 3` when also in `default`); `work` and cruise print `Profile: two (project entry)` |
| 5. Validation errors with path `supervisor.projects.ROOT`; missing dir allowed | `src/loop/config.rs:1663` and `tests/cli.rs:73006`: non-object `projects`, non-text `3`, empty `""`, unknown `"missing"`, and valid `"/no/such/dir": "two"` |
| 6. `loop/roles/config.md` and `loop/README.md` | Updated in diff; `tests/snapshots/loop/config/forms/expected.json` matches; `loop_prompts` 23 passed |
| Files without `projects` unchanged | `tests/cli.rs:73006` (without `projects`: `Profile one (default for claude), rounds: 3`, `Profile two, rounds: 3`, `Profile: one (default for claude)`) and existing snapshot tests in `cargo test --locked --quiet` |
| README gates | `cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked --quiet` exited 0 (lib 14 passed, `blt-loop` 79 passed, `cli` 877 passed / 1 ignored, `loop_prompts` 23 passed) |

## Contract notes

none

## Checks run

- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked --quiet`: exit 0 (14 lib, 79 `blt-loop`, 877 `cli` with 1 ignored, 23 `loop_prompts`)
- `blt-loop fingerprint`: `HEAD 9054cce897ac2da73af77b254276a730b2563ef5 diff 34b3a3609ef5 untracked e69de29bb2d1`

## Disputed

none

## Unrelated problems recorded

none

Worktree: /config/workspace/Billet-b234
Branch: b234-set-a-default-profile-for-each-project-in-the-loop-file
Fingerprint: HEAD 9054cce897ac2da73af77b254276a730b2563ef5 diff 34b3a3609ef5 untracked e69de29bb2d1
