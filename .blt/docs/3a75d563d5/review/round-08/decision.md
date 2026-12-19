# Decision: B204, round 08

## Verdict

changes needed

## Changes

### D1 (P1) Do not reuse a hash when Git stops using a bare store

- Change: When a change to Git settings makes Git stop using a bare store, return the same hash as fresh Git. If the cache cannot tell that Git still uses that store, do not reuse the old hash.
- Where: `src/loop/session_state.rs:164-180`, `:196-258`, `:293-301`; lead-1 in `audit-lead.md`.
- Done when: In one process, read `root_hash` at a bare SHA-256 root with `safe.bareRepository = all` in the file named by `GIT_CONFIG_GLOBAL`. Edit that same file to set `safe.bareRepository = explicit`, and read the hash again. Both reads match fresh `git hash-object --stdin` on the root path bytes and the two hashes differ. The test must fail on the round-08 code. Keep the 8 store tests and the macOS zombie test passing. Run two full macOS worktree tests in a row and all four Linux README gates on the final change.

## Rejected points

| Point | Reason |
| --- | --- |
| Reopen round-07 D1 | The bare-root test passes and fails on reconstructed round-07 code and on the mutant. Keep it. |
| Reopen the macOS free-place fix or zombie test | The two macOS logs show these tests passing. Keep the fix. |
| Accept round 08 as in report 2 | Report 2 has no findings. The lead probe shows a stale hash outside the cases that report checked. |
| Change the contract or scope | The contract already requires the cache to give the same value. No change is needed. |

## Decided by the person

No contract or scope change was requested. No contract point changed.

## Sources

- `blt show B204` (Hash `8eb2af388ec24105`)
- `.blt/docs/3a75d563d5/review/round-07/decision.md`
- `.blt/docs/3a75d563d5/review/round-08/handoff.md`
- `.blt/docs/3a75d563d5/review/round-08/audit-2.md`
- `.blt/docs/3a75d563d5/review/round-08/audit-lead.md`
- `blt-loop status B204`
