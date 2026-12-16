# Decision: B158, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Let accept list an untracked nested Git repository

- Change: When Git lists an untracked directory entry, use Git to check whether it is the root of a nested worktree with a commit. If so, keep the same fingerprint input as the public command and let the tree check include the gitlink. Do not skip errors for files or for directory entries that Git cannot confirm. Keep the full LF path check.
- Where: `src/loop/fingerprint.rs:132-182`; acceptance tests in `tests/cli.rs`.
- Done when: With a saved accepted tree, add a nested Git repository with a commit and leave it untracked. The public fingerprint and warning stay the same. `accept` succeeds without staging the path and lists `A nested` once. The test also checks that the real index stays unchanged. The unreadable LF path test and the README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| None. | D1 takes `lead-1`. No extra reports. |

## Decided by the person

The lead wrote: no new contract change; D1 is within A. Keep B, the
round 01 `lead-8` choice and the move of the symlink target point to B169.

Added later by the person (navigator, night mode, 2026-12-16): D1 is in
the scope of B121 (submodules and nested checkouts); a note is there.
The developer makes no code change for D1 in B158 and says so in the next
handoff. The lead of the next round decides the verdict.

## Sources

- `blt show B158` (contract, hash `ff213547673e44c9`).
- Round 06 `handoff.md` and `audit-lead.md`; round 05 `decision.md`.
- `status` showed only the round 06 lead report.
