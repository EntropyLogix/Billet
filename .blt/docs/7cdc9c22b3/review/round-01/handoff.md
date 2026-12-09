# Handoff: B138, round 01

## Summary

Restored the architect claim before the later checks in `loop_session_starts_the_contract_auditor`, and filtered refused roles out of `next_step` when a supervisor run is active.

## Changes

- `loop/bin/loop`: Added `active_supervisor_run`, `session_open_role_allowed`, and `open_optional_next` (`loop/bin/loop:433-490`), updated `open_next` (`loop/bin/loop:411-429`) so optional roles on open issues omit roles `session start` refuses, and updated `next_step` in `review` (`loop/bin/loop:362-370`) so it omits `--extra` when an active supervisor run has 0 extra auditors.
- `tests/cli.rs`: Restored `claim_by("architect")` before `exists("architect", ...)` in `loop_session_starts_the_contract_auditor`, updated the unclaimed designer refusal and other open-state `Next:` checks (`tests/cli.rs:13369-13557`), and checked the architect refusal `Next:` line in `loop_records_the_parts_the_run_and_the_supervisor` (`tests/cli.rs:24421-24432`).

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Later checks of `loop_session_starts_the_contract_auditor` run with the architect claim, as before B102 | `tests/cli.rs:13468-13475` restores `claim_by("architect")` after the `contract-auditor` check and asserts `exists("architect", ...)` returns `Next: blt-loop architect <id> (the architect continues)`, then `tests/cli.rs:13476` unclaims as before B102; `cargo test --locked --lib --test cli` passes (`loop_session_starts_the_contract_auditor ... ok`) |
| `next_step` does not offer a role that `session start` refuses in that state | `loop/bin/loop:411-490` filters open optional roles (`designer`, `architect`, `audit`) against `session_open_role_allowed` during an active supervisor run; `loop/bin/loop:362-370` omits `--extra` when `$ROLES_FILE` has 0 extra auditors; verified by `tests/cli.rs:13369-13377`, `13477-13510`, `13550-13557`, `24421-24432` |
| Designer refusal in the unclaimed state has a `Next:` line that does not offer the designer | `tests/cli.rs:13452-13459` asserts `exists("designer", "designer after a contract audit with no findings, not claimed")` gets `Next: blt-loop dev <id>` |
| Gates from the README pass | `sh -n loop/bin/loop` exits 0; `cargo fmt --all -- --check` exits 0; `cargo clippy --locked --all-targets -- -D warnings` exits 0; `cargo test --locked --lib --test cli` passes (13 lib, 346 cli, 0 failed); `cargo +1.89 test --locked` passes (13 lib, 0 main, 346 cli, 0 doc, 0 failed) |

## Contract notes

None.

## Checks run

- `sh -n loop/bin/loop`: exit 0
- `cargo fmt --all -- --check`: exit 0
- `cargo clippy --locked --all-targets -- -D warnings`: exit 0
- `cargo test --locked --lib --test cli`: 13 lib, 346 cli passed, 0 failed
- `cargo +1.89 test --locked`: 13 lib, 0 main, 346 cli, 0 doc passed, 0 failed

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b138
Branch: b138-keep-the-test-states-of-b102-and-the-designer-refusal-next-line-right
Fingerprint: HEAD d27c64a1c5fd4359a3c2c13c7c5834844fc067e5 diff eab2d9a5c74d untracked e69de29bb2d1
