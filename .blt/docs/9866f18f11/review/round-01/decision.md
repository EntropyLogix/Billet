# Decision: B238, round 01

## Verdict

accepted

## Changes

### D1 (P2) Accept Windows roles mirrors in snapshots

- Change: On Windows, map a `roles` file to the expected `run` link only when a sibling `run` file has identical bytes. Keep Unix symlink handling unchanged.
- Where: `tests/loop_prompts/sandbox.rs:452-480`.
- Done when: The helper is gated by Windows, requires both files and equal bytes, and the Linux gates pass. Windows execution evidence is recorded in the handoff.

### D2 (P2) Test equal and unequal Windows mirrors

- Change: Add a Windows-only snapshot test that accepts equal `roles` and `run` bytes and rejects different `roles` bytes.
- Where: `tests/loop_prompts.rs:1549-1580`.
- Done when: The test assertions cover both cases and the recorded billet-win runs pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All contract points are satisfied. |

## Decided by the person

No new contract text or person decision was needed.

## Sources

- `blt show B238`
- `.blt/docs/9866f18f11/review/round-01/handoff.md`
- `/config/workspace/Billet-b238/tests/loop_prompts/sandbox.rs`
- `/config/workspace/Billet-b238/tests/loop_prompts.rs`
- Local gate commands listed in `audit-lead.md`
