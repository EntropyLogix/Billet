# Decision: B204, round 02

## Verdict

changes needed

## Changes

### D1 (P2) Keep the cache in step with the current Git store

- Change: Make the shared cache give the current Git hash when a different Git store takes the same canonical path. Keep the startup fix for macOS.
- Where: `src/loop/session_state.rs:159-176` (lead-1).
- Done when: In one process, call `root_hash` in a SHA-1 repo, then replace its Git store with a SHA-256 store at the same path and call it again. Both results must equal a fresh `git hash-object --stdin` on the canonical path at the time of the call. Also show that the final worktree passes the two macOS runs in a row and all four Linux gates in the contract.

## Rejected points

| Point | Reason |
| --- | --- |
| Round 01 D1, D2, D3 | Done in round 02. Both macOS suite logs pass, the new test catches the recorded mutant, and the handoff lists all four passing Linux gates. |
| Report 2 verdict `accepted` | The checks of the macOS fix and Linux gates hold. The new probe shows the cache can return a different value from a fresh hash at the same path. Report 2 has no numbered findings. |

## Decided by the person

No change to the contract in this session. The shared cache is still allowed if it gives the same value.

## Sources

- `blt show B204` (Hash `0db88f9c95e96fa7`)
- `.blt/docs/3a75d563d5/review/round-01/decision.md`
- `.blt/docs/3a75d563d5/review/round-02/handoff.md`
- `.blt/docs/3a75d563d5/review/round-02/audit-2.md`
- `.blt/docs/3a75d563d5/review/round-02/audit-lead.md`
