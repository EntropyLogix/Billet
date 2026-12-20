# Decision: B230, round 01

## Verdict

accepted

## Changes

### D1 (P2) Preserve attachment from the saved combined run

- Change: Extended `loop_work_attach_uses_the_combined_run_without_the_roles_link` to verify attachment after the `roles` link is removed and after the old split `roles` plus `run` state is restored.
- Where: `tests/cli.rs:20334-20368`.
- Done when: The CLI test passes on the handoff code and fails with the old `roles_file.is_file()` condition. Verified.

### D2 (P2) Clean staged files after a failed link stage

- Change: Extended `failed_link_stage_removes_the_earlier_temp_file` to seed an existing saved `run` and verify its bytes remain unchanged when the link stage fails, while the earlier temp file is removed.
- Where: `src/loop/session_state.rs:1203-1231`.
- Done when: The unit test passes on the handoff code and fails when the shared cleanup loop is removed. Verified.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All contract points in the handoff are complete. |

## Decided by the person

No new contract text or scope decision was needed.

## Sources

- `.blt/docs/77c56cde61/review/round-01/handoff.md`
- `src/loop/work.rs:321-343`
- `src/loop/session_state.rs:576-620, 782-792`
- `tests/cli.rs:20334-20368`
- `src/loop/session_state.rs:1203-1231`
