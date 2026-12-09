# Handoff: B116, round 10

## Summary

The proof of the accepted change keeps gitlinks when Git diff settings
hide a named submodule. The closer can finish the same approved,
tested and merged fix after the setting changes.

## Changes

- Make `change_of` include gitlinks and show their commit IDs both when
  the closer records the proof and when it checks the proof.
- Extend the conflict report test with a named submodule and set
  `submodule.module.ignore=all` after the fast-forward.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Round 09 D1: keep gitlinks in the proof | `loop/bin/loop:1402-1405` sets the Git diff options for the shared proof. `tests/cli.rs:15179-15199` names `module` in `.gitmodules`, saves the yes, and sets the gitlink to the fix commit. `tests/cli.rs:15205-15232` saves the pass, fast-forwards, sets both ignore settings, and checks that finish closes the issue and the report on main shows the accepted and merged gitlink commits. |
| Round 08 D1: keep ignored files | `tests/cli.rs:15596-15631,15653-15736` checks refusal before changes for both gitlink path cases, and checks that a path only in main's history does not block the conflict stop or matching retry. |
| Round 08 D2: show the gitlink fix | `tests/cli.rs:15210-15232` keeps the `diff.ignoreSubmodules=all` case. The report names `module`, shows both commits, and does not say the patches are the same. |
| No yes | `tests/cli.rs:14927-14972` checks that the branch and index are restored, finish refuses, and no yes or report is saved. |
| Yes, gates and finish | `tests/cli.rs:14976-15135` checks that the pass is required and that finish after a fast-forward writes the report, removes the worktree and branch, and closes the issue. |
| Failed gate | `tests/cli.rs:15237-15299` checks that a failed gate leaves no pass, finish refuses, and a check for an old tip cannot save a pass. |
| Live closer session | Not verified. The tests run the commands, not a live session with a person. |

## Contract notes

None.

## Checks run

- Before the proof fix, `cargo test --locked --quiet --test cli
  loop_closer_conflict_gitlink_fix_is_in_committed_report` failed
  at `tests/cli.rs:7703`: the saved conflict approval no longer
  matched the accepted change. With the fix, `cargo test --locked
  --quiet --test cli loop_closer_conflict_gitlink_` passed all three tests.
- `sh -n loop/bin/loop`, `git diff --check`, `cargo fmt --all -- --check`,
  and `cargo clippy --locked --all-targets --quiet -- -D warnings` passed.
- `cargo test --locked --quiet --lib --test cli` and
  `cargo +1.89 test --locked --quiet` each passed 13 library and
  349 CLI tests.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b116
Branch: b116-let-the-closer-finish-after-a-person-approves-a-conflict-fix
Fingerprint: HEAD e801d386934dd53973c670ea1e064a3b7e2cc282 diff 93b80f650db5 untracked e69de29bb2d1
