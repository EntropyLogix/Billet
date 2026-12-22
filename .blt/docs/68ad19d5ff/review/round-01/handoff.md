# Handoff: B277, round 01

## Summary

Documented the single-machine rule for navigator note writes and the push/pull
handover between machines.

## Changes

Updated `loop/README.md` in the Navigator section. It now requires one machine
to write notes at a time, gives the stop, commit, push, pull and start handover,
and states that note locks and `blt-loop navigate inbox --wait` work on one
machine only.

## Evidence

| Item | Evidence (test file:line, or command and result) |
| --- | --- |
| Navigator notes contract | `nl -ba loop/README.md` shows the new rule and handover at lines 810-814. |
| Documentation case group: two machines writing the same notes | The README text covers the one-writer rule, the complete handover, and the one-machine scope of locks and `navigate inbox --wait`. This is documentation-only, so no executable regression test applies. |

## Contract notes

No contract notes were listed in the role header.

## Checks run

- `cargo fmt --check` passed.
- `cargo clippy --all-targets --all-features -- -D warnings` passed.
- `cargo test --all` passed.
- `git diff --check` passed.

## Disputed

None.

## Unrelated problems recorded

None.

Worktree: /config/workspace/Billet-b277
Branch: b277-document-navigator-notes-on-two-machines
Fingerprint: HEAD bb6f64159225a51519c5a4b91ea305720879226f diff e55344c00738 untracked e69de29bb2d1
