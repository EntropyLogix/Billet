# Decision: B204, round 03

## Verdict

changes needed

## Changes

### D1 (P2) Keep the cache in step with the common store in `GIT_COMMON_DIR`

- Change: When `GIT_COMMON_DIR` is set, add that directory's store identity and config contents to the cache key, or use it as the common dir for `append_store`. The cache must give the same value as fresh `git hash-object --stdin` when that store changes at the same path.
- Where: `src/loop/session_state.rs:192-277` (lead-1).
- Done when: With `GIT_DIR` and `GIT_COMMON_DIR` set, call `root_hash` with a SHA-1 common store, change its config to a SHA-256 store at the same path, and call `root_hash` again. Both values equal fresh `git hash-object --stdin` on the canonical path at the time of the call, and the values differ. The final worktree also passes the two macOS runs in a row and all four Linux gates in the contract.

### D2 (P2) Test the config-only cache invalidation

- Change: Add or extend a unit test that changes a repository's Git format by editing `.git/config` in place (same `.git` directory) after a cached `root_hash`. Check that the second `root_hash` equals a fresh `git hash-object --stdin` and differs from the first.
- Where: `src/loop/session_state.rs:937-982` (lead-2).
- Done when: In a copy with the `config`/`config.worktree` contents block in `append_store` removed, the test fails; with the current code it passes. The final worktree also passes the two macOS runs in a row and all four Linux gates in the contract.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 02 D1, replaced Git store at the same path | Done: `root_hash_follows_a_replaced_git_store` passes and checks both values against fresh `git hash-object --stdin`. The `GIT_COMMON_DIR` and config-only cases are new findings lead-1 and lead-2. |
| Round 02 report 2 `accepted` | No numbered findings; its checks of the macOS zombie fix, the replaced-store cache and the Linux gates hold. |
| Round 02 lead finding lead-1 | The replaced-store case is fixed. The env common dir case (lead-1) and the missing config-only test (lead-2) remain. |

## Decided by the person

No change to the contract in this session.

## Sources

- `blt show B204` (Hash `e455df881cddbcc5`)
- `.blt/docs/3a75d563d5/review/round-03/handoff.md`
- `.blt/docs/3a75d563d5/review/round-03/audit-lead.md`
- `.blt/docs/3a75d563d5/review/round-02/decision.md`
- `.blt/docs/3a75d563d5/review/round-02/audit-lead.md`
- `.blt/docs/3a75d563d5/review/round-02/audit-2.md`
- `blt-loop status B204` (no other round-03 auditor report)
