# Decision: B260, round 02

## Verdict

accepted

## Changes

None.

## Rejected points

| Point | Reason |
| --- | --- |
| `shared DIR` in a new config dir, killed at `DIR/index.md`, no foreign file: next `shared DIR` exits 2 (handoff, Unrelated problems; audit-lead.md, probe) | Not a finding on B260: one failed run, no journal stays, the next run passes; cause (settings scope moved before the notes undo) is from `9efda7f` (B255), not this diff. Already recorded as B261 (proposed). |
| Windows runtime of `remove_dir_if` with `DirectoryNotEmpty` (audit-lead.md, Not verified) | Not a finding: Windows clippy gate passes; no runtime proof of a problem. |

## Decided by the person

None. Contract points, with advice (no change advised):
- Undo keeps a non-empty dir and removes the journal: done (`batch.rs:2079-2090`, test `tests/cli.rs:79595` parts 1-3, mutant caught).
- A run that holds the loop file lock and writes the loop file removes old `.loop.json.tmp.<pid>` files: done (`navigate.rs:48-65`, `1655` before `drop(pin);`, `1869-1871`; test `tests/cli.rs:79763`, mutant caught).
- Done when, test 1 (config tree with `talk` from another project, new dir outside it): done; now also asserts the B255 pin file is removed, and a direct retry case.
- Done when, test 2 (`talk` killed before the rename): done.
- All README gates pass: done (run by the lead, all exit 0, Windows clippy included).

No contract point changed.

## Sources

- `.blt/docs/85e5fc351b/review/round-02/handoff.md`
- `.blt/docs/85e5fc351b/review/round-02/audit-lead.md` (the only report; no other auditors in this round)
- `.blt/docs/85e5fc351b/review/round-01/decision.md`
- `.blt/docs/85e5fc351b/questions/03-closer.md` (rework reason)
