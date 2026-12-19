# Decision: B204, round 01

## Verdict

changes needed

## Changes

### D1 (P2) Two full mac runs in a row with worktree changes

- Change: Run the full mac suite twice in a row on the final worktree changes with `tmp/remote-test.sh billet-mac /config/workspace/Billet-b204 'cargo test --locked'` and no `CLEAN=1`. Record both logs in the handoff.
- Where: `.blt/docs/3a75d563d5/review/round-01/handoff.md` (Evidence, Checks run); logs in `tmp/remote/`.
- Done when: two logs in a row have header `code: c80d774 + worktree changes` (or the current HEAD), `exit: 0`, and zero failed tests in all suites. The handoff lists both logs.

### D2 (P2) macOS-only zombie test

- Change: Add a `#[cfg(target_os = "macos")]` test in `tests/cli.rs` that makes a zombie child process and checks that `pid_running` is false for it and true for a live process. Record the proof in the handoff.
- Where: `tests/cli.rs`; `src/hold.rs:33-59` (macOS `SZOMB` check).
- Done when: the test passes on billet-mac in both full runs, and the handoff records that it fails when the macOS `SZOMB` check is removed. On Linux the test is not compiled and the Linux suite counts stay the same.

### D3 (P3) Handoff lists all four README gates

- Change: List all four README Development gates and their results in the handoff: `cargo fmt --all -- --check`, `cargo test --locked`, `cargo +1.89 test --locked`, `cargo clippy --locked --all-targets -- -D warnings`.
- Where: `.blt/docs/3a75d563d5/review/round-01/handoff.md` (Evidence, Checks run).
- Done when: the handoff has a result for each of the four gates, all exit 0.

## Rejected points

| Point | Reason |
| --- | --- |
| lead-3 | The person changed the contract to allow a shared same-value cache on all systems. No code change is needed. |

## Decided by the person

- Shared same-value cache on all systems: approved.
- Mac run with worktree changes, no `CLEAN=1`: approved. The contract now requires two full runs in a row.
- The contract now asks for a macOS-only zombie test (point 3).
- Dev lists all four README gates in the handoff (point 4).

Contract points changed with the person's approval (Hash `4e943f21536308ed`):

- `Do`: allows "a shared cache that gives the same value may change the number of git hash-object calls on all systems", and adds "Add a macOS-only test that makes a zombie child process and checks that pid_running is false for it and true for a live process."
- `Done when`: `tmp/remote-test.sh billet-mac /PATH/OF/WORKTREE 'cargo test --locked' passes all tests with the worktree changes, two full runs in a row, and all four README gates pass on Linux.`

## Sources

- `.blt/docs/3a75d563d5/review/round-01/audit-lead.md`
- `.blt/docs/3a75d563d5/review/round-01/handoff.md`
- `blt show B204` (Hash `4e943f21536308ed`)
- Person's answer in this session
