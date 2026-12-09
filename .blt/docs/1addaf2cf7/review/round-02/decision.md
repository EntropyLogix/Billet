# Decision: B116, round 02

## Verdict

changes needed

## Changes

### D1 (P1) End the saved yes when its rebase is aborted

- Change: Make the saved yes valid for one rebase only. After an
  abort, do not let a new rebase use the old yes, even if no close
  command sees the restored tip. Keep the yes for the same rebase
  across more than one stop, and keep a fresh approved try possible.
- Where: `loop/bin/loop:2236-2245,2396-2425,2662-2681`, `tests/cli.rs`.
- Done when: A test saves a yes, aborts, and does a second rebase on
  the same base with no new yes and no close command between attempts.
  The second try cannot save a gate pass or finish. It leaves no
  report and the issue stays in review. The tests for two stops and
  for a fresh approved try still pass.

### D2 (P2) Stop before Git applies a saved conflict fix

- Change: Keep Git from applying or staging a saved resolution in the
  closer's first rebase or when it continues an approved rebase. Stop
  at any new conflict before its fix, even with `rerere` and
  `rerere.autoupdate` enabled.
- Where: `loop/roles/closer-branch.md:10-14,29-36`, `tests/cli.rs`.
- Done when: With cached resolutions for two conflicts and
  `rerere.autoupdate` on, the closer's first rebase and the stop after
  the first approved fix both leave the new conflict unresolved in
  the index. Neither stop applies or stages its cached fix.

## Rejected points

| Point | Reason |
| --- | --- |
| None | |

## Decided by the person

No contract or scope change was asked for or made in this audit.

## Sources

- `audit-lead.md`: `lead-1` accepted as `D1`; `lead-2` accepted as `D2`.
- B116 contract, `handoff.md`, and the round 01 decision. No other
  audit reports in this round.
