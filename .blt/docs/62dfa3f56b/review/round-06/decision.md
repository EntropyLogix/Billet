# Decision: B159, round 06

## Verdict

changes needed

## Changes

### D1 (P1) Refuse chapter edits if the current marker cannot be read

- Finding: `lead-1` accepted.
- Change: For chapter close, remove and rename, tell a missing marker
  from a read error. A missing marker means `general`. If the marker
  exists but cannot be read, refuse before changing any file. Keep
  normal marker updates in the same batch as the edit.
- Where: `src/loop/navigate/edits.rs`, navigator CLI tests.
- Done when: In all three `lead-1` cases, the command exits 2, names
  `current.md`, gives no success output and changes no notes, index or
  metadata. After read access returns, start shows `zed` open and current.
  With a readable marker, close and remove select `general`, and rename
  keeps the renamed chapter current. With no marker, edits still work.

### D2 (P1) Allow the linked worktree's own path in its config

- Finding: `lead-2` accepted.
- Change: Accept `core.worktree` in the linked worktree's own config
  when it names that linked worktree and main is clear. Do not use the
  linked path as the main path. Keep the Git-free lookup and refusal
  for a bare or unclear main checkout.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Done when: In `lead-2`, `show api` reads the main note and `remove`
  deletes only that note. The fixed last line prints once. The Git
  shim records no calls; branch notes, both registries and both
  indexes stay unchanged. The bare and `BLT_DIR` tests still pass.

### D3 (P1) Match Git character classes in include paths

- Finding: `lead-3` accepted.
- Change: Match the valid Git character class in `lead-3`. Do not load
  an include that does not match. Keep the bare refusal for an include
  that matches and makes the repo bare. Do not call Git.
- Where: `src/loop/issue.rs`, navigator CLI tests.
- Done when: The unused `[[:digit:]]` include in `lead-3` does not
  block removal of the main decision. A pattern with a class that
  matches still loads its include and refuses as bare. The shim records
  no calls; branch notes, both registries and both indexes stay
  unchanged. Keep the round 05 include tests and README gates passing.

## Rejected points

| Point | Reason |
| --- | --- |
| None | All three findings are in the current contract. |

## Decided by the person

No new contract or scope decision was needed. No contract text changed.

## Sources

- Round 06 `audit-lead.md`: only auditor report, `lead-1` through `lead-3`.
- Round 06 `handoff.md`, round 05 `decision.md`, B159, `design.md` and
  `architecture.md`.
