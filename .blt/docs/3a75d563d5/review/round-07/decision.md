# Decision: B204, round 07

## Verdict

changes needed

## Changes

### D1 (P1) Use the store that Git uses when the root is a bare store

- Change: When the root itself is a bare store, its store must be the cache store, not an ancestor worktree's `.git` store. If the cache cannot tell which store Git will use, do not use a cached hash. Keep the round-07 store validity checks and the passing cases.
- Where: `src/loop/session_state.rs:293-323`; lead-1 in `audit-lead.md`.
- Done when: Add a test with a bare SHA-256 store inside a SHA-1 worktree. Read the hash for the bare root, move the bare `HEAD` aside, and read the hash again in the same process. Both reads must match fresh `git hash-object --stdin` and the hashes must differ. The test must fail on round-07 code. Keep all 7 existing root hash tests passing. Run the two full macOS worktree tests in a row and all four README gates on Linux on the final change.

## Rejected points

| Point | Reason |
| --- | --- |
| Reopen round-06 D1 for an inner `.git` store | The new test passes and fails on reconstructed round-06 code. Keep it. |
| Reopen the macOS zombie or free-place fix | Round 07 does not change it. Both final macOS logs show the named tests and `mac_pid_running_ignores_zombie_child` pass. |
| Reopen earlier cache cases | The replaced-store, config-only, `GIT_COMMON_DIR` and Git file tests still pass. |
| Change the contract | No contract change is needed. lead-1 is inside the same-value cache requirement. |

## Decided by the person

No change to the contract or scope in this session. No contract point changed.

## Sources

- `blt show B204` (Hash `dd8c5871bba88fb7`)
- `.blt/docs/3a75d563d5/review/round-06/decision.md`
- `.blt/docs/3a75d563d5/review/round-07/handoff.md`
- `.blt/docs/3a75d563d5/review/round-07/audit-lead.md`
- `blt-loop status B204`
