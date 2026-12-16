# Audit: B139, round 01 (lead)

## Verdict

accepted

## Code state

Code matches the handoff (HEAD 2a5a185, diff 08480bf3ec64). Audited in /config/workspace/Billet-b139. The branch is behind main by 2 commits (52e2fb4, fcd65b7, "Hold issue numbers"); the rebase belongs to the close step.

## Findings

None.

## Verified claims

- Gates: `cargo fmt --check` and `cargo clippy --locked --all-targets -D warnings` pass. `cargo test --locked --test cli loop_receive`: 59 passed. The new test `loop_receive_stops_for_a_local_issue_with_the_same_number` passes (tests/cli.rs:39146). Not re-run: the full suite and the 1.89 toolchain (the handoff claims them; not confirmed by me).
- Check before the hold: `candidate.rs` runs `local_number_owner` for a new key before `pc_renumber`, push and merge. The test asserts no audit, no merge, no comment, local main, origin, index, status and file unchanged, and `blt check` clean. Covers untracked open, intent-to-add open and staged closed.
- Mutants, in a copy outside the repository, run on `loop_receive*`:
  - drop `base_number.is_none()` (check also for existing keys): caught (3 other receive tests fail).
  - read only `open`, not `closed`: caught by the new test.
  - number never matches: caught by the new test.
  - check removed: caught by the new test.
- First-round cases:
  - missing registry dir: checked by reading (`NotFound` is skipped, contract.rs:459).
  - unreadable file or dir: checked by reading (stops with "cannot read the local registry"); no probe.
  - not made by the tool (symlink, dot file, non-.md, no number header): skipped by code; no probe.
  - empty file: skipped (no number header); no probe.
  - failing in the middle: not used here, because the check only reads and runs before any write.
  - parallel work: not used here, because receive already holds numbers (B126, separate issue).
  - submodules, renames, long histories, other OS, case-insensitive file system: not used here, because the check reads two fixed directories of the main checkout.
  - a run started again: the test shows the state is unchanged after the stop, so a rerun is the same.

## Not verified

- A malformed number in an unrelated local issue stops receive with the number error (via `check_issue_number`). Confirm by a probe if this is not wanted.
- Scratch copy /config/workspace/tmp-b139-lead was not deleted: the safety check refused `rm -rf` on it. The person must remove it.
