# Decision: B204, round 04

## Verdict

changes needed

## Changes

### D1 (P2) Follow a Git file in `GIT_DIR` in the cache key

- Change: When `GIT_DIR` is set to a Git file, resolve it as `git_link` does for a `.git` file and add the target store identity and config contents to the cache key, including its common dir. The cache must give the same value as fresh `git hash-object --stdin` when that Git file changes its target or the target store config changes at the same path.
- Where: `src/loop/session_state.rs:260-263` and `src/loop/session_state.rs:304-338` (lead-1).
- Done when: With `GIT_DIR` set to a Git file, call `root_hash` and check it equals fresh `git hash-object --stdin`; rewrite that Git file in place to point to a store with the other object format, call `root_hash` again, and check it equals fresh `git hash-object --stdin` and differs from the first value. Add a unit test that fails when the Git file is not followed. The final worktree also passes the two macOS runs in a row and all four Linux gates in the contract.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 03 D1, `GIT_COMMON_DIR` common store | Done: `root_hash_follows_a_common_dir_config_change` passes and mutant M2 fails it. The `GIT_DIR` Git file case is lead-1. |
| Round 03 D2, config-only cache invalidation test | Done: `root_hash_follows_an_in_place_config_change` passes and mutant M1 fails it. |
| Round 02 D1, replaced Git store at the same path | Done: `root_hash_follows_a_replaced_git_store` passes and checks both values against fresh `git hash-object --stdin`. |
| Round 02 report 2 `accepted` | No numbered findings; its checks of the macOS zombie fix, the replaced-store cache and the Linux gates hold. |
| Round 02 lead finding lead-1 | The replaced-store case is fixed. The env common dir case is fixed in round 04; the env Git file case is lead-1. |

## Decided by the person

No change to the contract in this session.

## Sources

- `blt show B204` (Hash `d40aeca3535c4d81`)
- `.blt/docs/3a75d563d5/review/round-04/handoff.md`
- `.blt/docs/3a75d563d5/review/round-04/audit-lead.md`
- `.blt/docs/3a75d563d5/review/round-03/decision.md`
- `.blt/docs/3a75d563d5/review/round-03/audit-lead.md`
- `blt-loop status B204` (no other round-04 auditor report)
