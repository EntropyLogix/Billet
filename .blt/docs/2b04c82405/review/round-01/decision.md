# Decision: B273, round 01

## Verdict

changes needed

## Changes

### D1 (P3) Tests for the two guard conditions of `shared_files_dir` (lead-1)

- Change: add tests that fail when `plain_dir` or `self.shared` is dropped from `shared_files_dir`. Cases: (1) `navigate shared DIR` where the only entry of `DIR` is a regular file named `files`, and where it is a symlink named `files`: exit 2, the new Next line, no `index.md`, `open.md` or `topics/` made, the entry unchanged; (2) `navigate place DIR` where `DIR` has only `files/`: refused as today (`the file .../files was not made by blt-loop.`, `Next: blt-loop navigate place DIR`). No change to product code.
- Where: `tests/cli.rs` (next to `loop_navigator_shared_accepts_only_files_folder_and_keeps_it`); `src/loop/navigate.rs:815-817` is the code under test.
- Done when: mutants M1 (`name == b"files"` without `plain_dir`) and M2 (`name == b"files"` without `self.shared`) each fail at least one test; the README gates pass.

## Rejected points

| Point | Reason |
| --- | --- |
| A foreign `index.md` or a partial notebook (`topics/` only) next to `files/` still gives `Next: blt-loop navigate shared DIR` | Old repair message for a damaged notebook, not unknown content in a new directory; the contract asks for no change there. |
| A read-only loop file leaves `index.md`, `open.md`, `topics/` made after `cannot write ~/.config/blt/loop.json` | Same with an empty directory on `main`; not from this change, outside this issue. |
| `.DS_Store` or `.git` next to `files/` is refused | The contract accepts only `files/` and refuses other content; the message gives a way out. |

## Decided by the person

No contract point needs a decision; the contract is not changed.

## Sources

- `.blt/docs/2b04c82405/review/round-01/audit-lead.md` (lead-1). No other auditor reports.
