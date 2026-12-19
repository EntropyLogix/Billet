# Decision: B204, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Keep the same hash as Git when the active store changes

- Change: If Git stops using the cached store and falls back to a parent store, return the current hash. Use a fresh hash when the cache cannot tell which store Git will use. Keep the passing cache cases and the macOS liveness fix.
- Where: `src/loop/session_state.rs:164-179`, `277-299`, `360-395`; lead-1 in `audit-lead.md`.
- Done when: Add a test with a SHA-256 store inside a SHA-1 store. Read the inner hash, move the inner `.git/HEAD` aside, and read the hash again in the same process. Both reads must match fresh `git hash-object --stdin` and the hashes must differ. The test must fail on round-06 code. Keep all six existing root hash tests passing. Run the two full macOS worktree tests in a row and all four README gates on Linux on the final change.

## Rejected points

| Point | Reason |
| --- | --- |
| Round-06 report 2 verdict `accepted` | No numbered findings to rule on. Its passing checks do not cover the parent-store fallback in lead-1. |
| Reopen round-05 D1 | Both new Git file tests pass now and fail on saved round-05 code. Keep them. |
| Reopen the macOS fix or add the timing work to B204 | Both final macOS logs pass, including the zombie test. B207 tracks the earlier timing failures. |

## Decided by the person

No change to the contract or scope in this session.

## Sources

- `blt show B204` (Hash `a5553aa68326857a`)
- `.blt/docs/3a75d563d5/review/round-05/decision.md`
- `.blt/docs/3a75d563d5/review/round-06/handoff.md`
- `.blt/docs/3a75d563d5/review/round-06/audit-2.md`
- `.blt/docs/3a75d563d5/review/round-06/audit-lead.md`
- `blt-loop status B204`
