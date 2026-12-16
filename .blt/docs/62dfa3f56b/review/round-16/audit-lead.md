# Audit: B159, round 16 (lead)

## Verdict

changes needed

## Code state

Matches the handoff: HEAD `ca248cf8ca0a6019b5754e08d66aa1587e8d72da`,
diff `a9fd59cad399`, untracked `5cb30ebff89b`. The probes and mutants
used new temporary directories. Git status did not change in the
issue worktree.

## Findings

### lead-1 (P1) An identity read error makes recovery lose its undo record

- Kind: forced failure
- Where: `src/loop/navigate/batch.rs:1592` and `:1569`.
- Problem: Sealed rollback treats an error reading a new file's ID as
  proof the file is not its own. Recovery then removes the journal,
  leaving part of an uncommitted write. This breaks Done when 7. No
  other program needs to change the notes.
- Reproduce: On fresh 1.5.x notes, stop `remove thread zed.T10` just
  after it publishes `chapters/zed/history.md`. During the first
  `show chapter general`, make `statx` return `EIO` only on that path.
  The probe saw exit 0 and the active journal gone. A second read
  without the fault also returned 0. All old files matched, but the
  new `history.md` still held the old done thread. The control, with
  no `EIO`, restored the exact old tree.
- Expected: An ID read error does not settle whether the file is the
  batch's own. Refuse the read, keep the active journal, and restore
  the exact old tree when a retry can read the ID. Keep files proved
  foreign.

## Verified claims

- Round 15 D1: The tests at `tests/cli.rs:41797`, `:41934` and
  `:42169` passed. They check stops around publish, stops after a
  stage unlink in both rollback and recovery, and first 1.5.x writes
  without links or no-replace rename. The assertions at `:42021-42039`
  check two reads, exact tree contents, and no stage files or journal.
  The loop covers both new paths and foreign files (empty and not
  empty) and directories. Only the new error case in `lead-1` remains.
- D1 journal checks: `batch.rs:97-119` writes the phase and IDs;
  `:1512-1533` seals them before publish; `:1587-1604` checks them
  after the stage is gone. An ID key outside `new_writes` is refused
  at `:852-856`. Probes with old two-field `staged` and `sealed`
  journals kept a late foreign file and removed a published file,
  respectively. The old linked and marked journal tests at
  `tests/cli.rs:41670` and `:42105` passed.
- Round 15 D2: The test at `tests/cli.rs:42047` passed. It stops
  after the first active-slot rename, checks there is no stage file,
  and puts a foreign file in each new path in turn. Two reads check
  the tree and remove all journal and stage files. The shim hooks
  are at `tests/cli/loop_navigator_fault.c:205` and `:280-308`.
- Mutants: D1 accepted any regular target ID instead of comparing
  IDs; the test failed at `tests/cli.rs:42029`. D2 wrote `sealed`
  instead of `staged`; the test failed at `:42088`. Both ran only
  their named CLI test in a copy. No mutant for old journal formats
  or the read-error case: both were checked by probes. No new tests
  for other contract points in this handoff.
- All 66 navigator CLI tests passed. Format, diff check, Clippy, and
  full stable and Rust 1.89 tests passed (603 passed, 1 ignored on
  each). Both MSVC target checks passed.
- No `Contract notes:` IDs were listed. No scope or contract change
  is needed.

## Not verified

- Windows code was checked for both MSVC targets, not linked or run.
