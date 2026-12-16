# Audit: B159, round 17 (lead)

## Verdict

accepted

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `ce04b0ee1876`, untracked `5cb30ebff89b`. I read the diff from its
base, including the new files. The probes and mutants used new
temporary directories. Git status did not change in the issue worktree.

## Findings

None.

## Verified claims

- Round 16 D1: `batch.rs:1587-1606` distinguishes ID read errors from
  missing, non-file and foreign targets. `path_identity` reports read
  errors other than `NotFound` (`:1724-1745`). `recover_one` reports the
  error with its path and removes the active journal only after undo
  succeeds (`:1562-1573`).
- The new test (`tests/cli.rs:42047-42109`) passed. The fault shim returns
  `EIO` on the chosen path (`tests/cli/loop_navigator_fault.c:216-230`).
  The test stops a first 1.5.x remove after publish for `history.md`
  and `.state.json`. It checks exit 2, no normal output, the recovery
  error and the same active journal. Two reads without the fault check
  the full old tree and no stage files or journal.
- The older sealed format has no saved IDs. A probe stopped a first
  1.5.x remove after publish and used the old two-field format for its
  journal. With `statx` returning `EIO` on `history.md`, the read
  refused and kept the journal bytes. Two reads without the fault
  restored the old tree and left no stage files or journal.
- Round 15 D1 and D2 still pass. `tests/cli.rs:41797` checks stops around
  publish without links or no-replace rename. `:41934` checks stops
  during rollback and recovery with late files and directories.
  `:42114` checks both late targets before stage creation and
  `:42172` checks an old marked journal. The tests check the restored
  tree and the absence of stage files and journals.
- I checked the navigator tests for close, reopen, find, move, rename,
  pause, scope and 1.5.x reads; the remove tests include the shared
  lookup, fixed output, foreign files and failed writes. A separate
  probe moved a replacement to another chapter, removed the middle
  decision, and closed both parents of the live replacement. Reads did
  not write, reopen still refused, and pause let remove work. After
  remove and resume, the old choice could reopen; the next choice got
  a fresh number.
- Mutants: swallowing the ID read error made the test fail on the exit
  code (`tests/cli.rs:42082`). Reporting the error but deleting the
  active journal made it fail on journal retention (`:42092`). Both
  used only the new test in a copy. No other contract point has a new
  or changed test in this round; the old sealed case used a probe.
- Format, diff check and Clippy passed. The full tests on stable and
  Rust 1.89 each had 604 passed, 0 failed, 1 ignored. The
  `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc` checks passed.
- No `Contract notes:` IDs were listed. No contract or scope change
  is needed.

## Not verified

Windows was checked for both MSVC targets, not linked or run.
