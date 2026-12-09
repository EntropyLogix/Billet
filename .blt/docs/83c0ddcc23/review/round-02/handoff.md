# Handoff: B143, round 02

## Summary

Use `design`, `arch` and `nav` as commands. Keep the stored role names.
The `Next:` command for an old name keeps `BLT_DIR` as given.

## Changes

- Keep the round 01 command and text changes.
- Quote literal words in the refusal, including the `BLT_DIR` value.
  The old command still runs no role.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| `design`, `arch` and `nav` start their roles | `tests/cli.rs:8074-8081`, `8123-8128` and `31161` check the roles. The first two also check the stored claim names. |
| `session start` and `session one` use `design` and `arch` | `tests/cli.rs:13446-13453` and `13528-13539` check the start forms and stored session names. `tests/cli.rs:12641-12660` checks the one-role forms, their session names and the arch prompt. |
| Old names refuse without work | `tests/cli.rs:11669-11741` checks exit 2, exact `Next:` commands, no output on stdout, and no change to the issue, files or agent calls. It covers all three old names and both session forms. |
| Stored names and notes still work | `tests/cli.rs:8940-8970` and `8995-9013` check old role notes; the session tests check stored role names. `tests/cli.rs:31225-31229` checks the stored navigator marker and index signature. |
| Help and guides give the new names | `tests/cli.rs:17761` checks the help and role rules. `git grep` for the old commands in `loop`, `README.md`, `CONTRIBUTING.md` and `site` found only the stored navigator marker, not a command. |
| D1 (lead-1): `Next:` keeps the registry | `tests/cli.rs:11746-11794` checks that the refusal leaves both registries unchanged. Running the printed command in `sh` claims only the issue at the literal path. Before the fix, that command claimed the issue under the test home. |

## Contract notes

None.

## Checks run

- `cargo test --locked --quiet --test cli loop_renamed_command`: both tests passed.
- `sh -n loop/bin/loop`, `git diff --check` and `cargo fmt --all -- --check` passed.
- `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet` and `cargo +1.89 test --locked --quiet`: 378 tests passed on each toolchain.
- `git status --short` after the tests showed only the ten B143 files in the worktree.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b143
Branch: b143-name-the-designer-architect-and-navigator-commands-design-arch-and-nav
Fingerprint: HEAD 922ffa18fe481cf33d1fa94c7c9b654bf4c1576e diff 62602d75e852 untracked e69de29bb2d1
