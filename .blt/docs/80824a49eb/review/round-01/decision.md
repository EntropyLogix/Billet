# Decision: B109, round 01

## Verdict

changes needed

## Changes

### D1 (P1) Refuse the host before any repository write

- Change: Accept `lead-1`. Check the host and login before holds, fork locks and worktree cleanup. Keep the safety checks for runs that can go on.
- Where: `src/loop/sync/contribute.rs`, `src/loop/sync.rs`, `src/loop/receive/preflight.rs`.
- Done when: An offline test sees no new hold or lock during refusal, an existing active or left-behind hold stays unchanged, and `contribute` leaves a prunable worktree record in place.

### D2 (P2) Give receive host advice when gh is absent

- Change: Accept `lead-2`. Read the host before the `gh` install check. Give the GitHub-only message and manual `Next:` on GitLab. On an unknown host say to install and log in with `gh` only if it is GitHub Enterprise. Keep the normal install advice for `github.com`.
- Where: `src/loop/receive/list.rs`, `src/loop/receive/preflight.rs`.
- Done when: Offline tests run `receive` and `receive N` without `gh` on `PATH` for all three host cases and check the message, `Next:` and unchanged repo state.

### D3 (P2) Check the known host before the GitHub path

- Change: Accept `lead-3`. Check for a known non-GitHub host without requiring a valid GitHub repo path. Keep repo path validation for hosts that can go on.
- Where: `src/loop/receive/list.rs`, `src/loop/receive/preflight.rs`, `src/loop/receive.rs`.
- Done when: Offline tests for both receive forms show the GitLab refusal and manual `Next:` for a subgroup path and a GitLab HTTP URL.

### D4 (P2) Read the host from SSH URLs without a user

- Change: Accept `lead-4`. Recognize the host in `HOST:PATH` without an explicit user. Do not treat local paths as hosts.
- Where: `src/loop/remote.rs`, `src/loop/sync/contribute.rs`.
- Done when: An offline test for `contribute` shows the GitLab refusal and manual `Next:` for `gitlab.com:OWNER/REPO.git`, and local paths still pass the parser's local-path tests.

### D5 (P2) Keep refusal tests offline even when they fail

- Change: Accept `lead-5`. Block external Git transport in the refusal fixtures. Keep the fake host names to test the messages.
- Where: `tests/cli.rs`, the `contribute` and `receive` host refusal tests.
- Done when: The normal tests pass, and skipping the host check fails the tests without a request to a real remote.

### D6 (P3) Prove sync works without gh

- Change: Accept `lead-6`. Run the GitLab sync test with no `gh` on `PATH`. Report that setup in the next handoff.
- Where: `tests/cli.rs:40547`, next handoff.
- Done when: The test passes with no `gh` on `PATH`, and the handoff matches the test.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All six findings need a change. |

## Decided by the person

None. Changes 1 and 2 and the offline test requirement need rework; the contract text and scope stay the same. Keep the Git-only path in change 3 and the README text in change 4.

## Sources

- `blt show B109`
- `handoff.md`
- `audit-lead.md` (lead report only; no other auditor reports for this round)
