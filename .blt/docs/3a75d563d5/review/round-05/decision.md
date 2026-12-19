# Decision: B204, round 05

## Verdict

changes needed

## Changes

### D1 (P1) Keep the same hash as Git for valid Git file targets

- Change: A Git file used through `GIT_DIR` or `.git` must not give a stale `root_hash` for a valid target path. Keep spaces and path bytes that Git uses, or skip the cache when the target cannot be read as Git reads it. Keep the working cases for store, config and common dir changes.
- Where: `src/loop/session_state.rs:260-263`, `281-298`; lead-1 in `audit-lead.md`.
- Done when: Add tests that retarget one Git file from a SHA-1 store to a SHA-256 store whose paths differ only in trailing spaces and, on Unix, in non-UTF-8 bytes. Check both hashes against fresh `git hash-object --stdin` and check that the values change. The tests must fail on round-05 code. Keep the four existing root hash tests passing. Run the two full macOS worktree tests in a row and all four README gates on Linux on the final change.

## Rejected points

| Point | Reason |
| --- | --- |
| Reopen the replaced-store, config-only or `GIT_COMMON_DIR` cases from prior rounds | All three tests pass. Only Git file target paths in lead-1 need change here. |
| Round-05 report 2 verdict `accepted` | No numbered findings to rule on. Its passing checks do not cover the two Git file paths that gave a stale hash in the lead's probes. |
| Reopen the macOS zombie or free-place fix | Both full macOS logs show the new zombie test and the tests named in the issue passing. Keep the fix and tests. |

## Decided by the person

No change to the contract in this session.

## Sources

- `blt show B204` (Hash `7f7a2f5b5090bbc8`)
- `.blt/docs/3a75d563d5/review/round-04/decision.md`
- `.blt/docs/3a75d563d5/review/round-05/handoff.md`
- `.blt/docs/3a75d563d5/review/round-05/audit-2.md`
- `.blt/docs/3a75d563d5/review/round-05/audit-lead.md`
- `blt-loop status B204`
