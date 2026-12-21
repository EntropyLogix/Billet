# Archive: B240

## Work

Made `loop_cruise_end_retry_and_second_reader` stable on macOS (`billet-mac`).

- Cause: test setup only. `UnixStream::pair()` with `drop(peer)` only can leave the peer open on macOS when a sibling fork inherits the descriptor before `FD_CLOEXEC`. Production code writes and flushes before `write_offset`.
- `tests/cli.rs`: called `stream.shutdown(std::net::Shutdown::Write).unwrap()` before `drop(peer)` with no sleep, and formatted stderr with `{:?}` so non-printing bytes show on failure.
- No production code changed.

## Decisions

- Preparation (navigator, under decision 366): no designer, architect, or contract audit; lead auditor only, because the contract is small and clear.
- Round 01 rework (navigator, under decision 320): recorded the `billet-mac` full test run (`tmp/remote/billet-mac-20261221-075137.log`) and inherited-peer probe (`tmp/b240-probe/probe.rs`) for D1 with no new code, because the dev session could not reach `billet-mac`.

## Rejected points

None.

## Commits

3b1e40d Make the cruise end retry output test stable on macOS

## Full documents

Full documents commit: 38b05537a0cb8db397083a6e3ab5d7c79249968e
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9cddf9c38e/review/round-01/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9cddf9c38e/review/round-01/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9cddf9c38e/review/round-01/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9cddf9c38e/review/round-02/audit-lead.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9cddf9c38e/review/round-02/decision.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9cddf9c38e/review/round-02/handoff.md'
git show '38b05537a0cb8db397083a6e3ab5d7c79249968e:.blt/docs/9cddf9c38e/sessions.jsonl'
