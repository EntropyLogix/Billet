# Decision: B57, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Test that a `gone` session still blocks a new start

- Change: add a test (in `loop_session_starts_a_failed_role_again` or a new `loop_*` test) in which a role session ends as `gone`: its process is killed so that no exit code is written, and `session wait` prints `NN-ROLE: ended, the process is gone without an exit code`. Then `session start` of the same role in the same round must be refused with `a session of ROLE in round NN of ID already exists; blt-loop does not start it again.` No change to product code. From lead-1.
- Where: `tests/cli.rs`.
- Done when: the new test passes; with `'' | 0 | *[!0-9]*) return 1 ;;` in `session_failed` (`loop/bin/loop:2794`-`2799`) changed to `'' | 0) return 1 ;;`, the new test fails; `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings` and the full test suite pass; the handoff names the test file:line.

## Rejected points

| Point | Reason |
| --- | --- |
| A test for a `stopped` last session | Not reachable: `session stop` sets the run to `stopped` (`loop/bin/loop:3086`), `session start` needs a running run, and a new `work` run removes the sessions (`loop/bin/loop:3210`). |
| A session with an open question that ended with a non-zero exit code (audit-lead.md, "Not verified") | Outside the contract cases; the supervisor answers questions before it looks at exit codes (`roles/supervisor.md`, "Results of wait"). |

## Decided by the person

None. No contract or scope point is open: the contract restarts a session after "a non-zero exit code"; a `gone` session has no exit code, so it blocks, as the handoff and `loop/README.md` say. No contract point is changed.

## Sources

- .blt/docs/83d66f/review/round-01/audit-lead.md (the only report of this round; `blt-loop status B57` lists no other auditor)
