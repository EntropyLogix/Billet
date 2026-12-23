# Decision: B279, round 02

## Verdict

accepted

## Changes

### D1 (P2) Close the broken-pipe reader before spawn

- Change: `loop_navigator_channel_broken_pipe_preserves_marks` now creates a pipe, drops its read end before starting each child, and gives the write end to child stdout. Existing non-zero exit and mark-preservation assertions stay strict.
- Where: `tests/cli.rs:85411-85449`.
- Done when: source inspection found the required ordering, and the targeted test passed after rebuilding stale Cargo artifacts.

## Rejected points

| Point | Reason |
| --- | --- |
| Product-code change | The diff changes only the Unix test and the product code is unchanged. |
| Additional change for test 2 | The previous decision recorded 30 of 30 stressed runs and a forced-delay run passing. No new evidence requires a change. |
| New contract text | The existing issue contract covers the requested test scope. |

## Decided by the person

- No contract or scope text was changed in this session.

## Sources

- B279 contract and round 02 handoff.
- Round 01 decision and lead audit.
- `tests/cli.rs` diff and targeted test result.
- Full `cargo test --locked -q` result and passing rerun of the unrelated flaky test.
